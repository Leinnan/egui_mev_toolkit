import Foundation
import MevApplePlatform
import MevAppleTerminal
import Observation
import OSLog
import SwiftTerm
#if os(iOS)
import UIKit
#else
import AppKit
#endif

/// Applies a `MevTerminalTheme` to a `SwiftTerm.TerminalView`.
@MainActor
public extension MevTerminalTheme {
    func apply(to view: SwiftTerm.TerminalView) {
        view.nativeBackgroundColor = backgroundColor
        view.nativeForegroundColor = foregroundColor
        view.caretColor = caretColor
        view.selectedTextBackgroundColor = selectionColor
        view.installColors(ansi.map { rgb in
            SwiftTerm.Color(
                red: UInt16((rgb >> 16) & 0xFF) * 257,
                green: UInt16((rgb >> 8) & 0xFF) * 257,
                blue: UInt16(rgb & 0xFF) * 257
            )
        })
    }
}

public extension Notification.Name {
    static let mevTerminalThemeDidChange = Notification.Name("dev.mev.terminalThemeDidChange")
}

/// Manages persistent `SwiftTerm.TerminalView` instances across view switches.
/// Output is fed directly into the emulator so switching tabs never loses screen state.
@MainActor
@Observable
public final class MevSwiftTermSessionManager {
    public enum StreamState: Equatable, Sendable {
        case idle
        case attaching
        case attached
        case closed
    }

    public static let minimumGrid = (cols: UInt16(10), rows: UInt16(3))

    public let scrollbackLines: Int
    public let fontSizeStorageKey: String
    public let fontFamilyStorageKey: String
    private let logger: Logger
    private let defaults: UserDefaults

    @ObservationIgnored public var sendInput: (_ sessionId: String, _ bytes: [UInt8]) -> Void = { _, _ in }
    @ObservationIgnored public var sendResize: (_ sessionId: String, _ cols: UInt16, _ rows: UInt16) -> Void = { _, _, _ in }
    @ObservationIgnored public var onTitleChanged: (_ sessionId: String, _ title: String) -> Void = { _, _ in }
    @ObservationIgnored public var onCwdChanged: (_ sessionId: String, _ cwd: String) -> Void = { _, _ in }
    @ObservationIgnored public var configureView: (MevSwiftTermController) -> Void = { _ in }

    public private(set) var unreadSessionIds: Set<String> = []
    public private(set) var fontSize: CGFloat
    public private(set) var visibleGrid: (cols: UInt16, rows: UInt16)?

    @ObservationIgnored public let focusController = MevTerminalFocusController()
    @ObservationIgnored private var sessions: [String: MevSwiftTermController] = [:]
    @ObservationIgnored public private(set) var visibleSessionId: String?
    @ObservationIgnored public private(set) var viewportSize: CGSize
    @ObservationIgnored public private(set) var fontFamily = ""
    @ObservationIgnored public var currentTheme: MevTerminalTheme

    public init(
        defaults: UserDefaults = .standard,
        scrollbackLines: Int = 10_000,
        fontSizeStorageKey: String = "mev.terminal.fontSize",
        fontFamilyStorageKey: String = "mev.terminal.fontFamily",
        logSubsystem: String = "dev.mev.terminal"
    ) {
        self.defaults = defaults
        self.scrollbackLines = scrollbackLines
        self.fontSizeStorageKey = fontSizeStorageKey
        self.fontFamilyStorageKey = fontFamilyStorageKey
        self.logger = Logger(subsystem: logSubsystem, category: "Terminal")
        #if os(iOS)
        self.viewportSize = CGSize(width: 390, height: 560)
        #else
        self.viewportSize = CGSize(width: 900, height: 600)
        #endif
        let stored = defaults.double(forKey: fontSizeStorageKey)
        self.fontSize = stored > 0 ? MevTerminalFont.clamp(CGFloat(stored)) : MevTerminalFont.defaultSize
        self.fontFamily = defaults.string(forKey: fontFamilyStorageKey) ?? ""
        self.currentTheme = MevTerminalTheme.automatic(dark: Self.systemIsDark)
    }

    public func controller(for id: String) -> MevSwiftTermController {
        if let existing = sessions[id] { return existing }
        let controller = MevSwiftTermController(
            id: id,
            manager: self,
            frame: CGRect(origin: .zero, size: viewportSize),
            font: MevTerminalFont.font(size: fontSize, family: fontFamily),
            theme: currentTheme,
            scrollbackLines: scrollbackLines
        )
        sessions[id] = controller
        configureView(controller)
        return controller
    }

    public func streamState(of id: String) -> StreamState {
        sessions[id]?.streamState ?? .idle
    }

    public func prepareAttach(_ id: String) -> (cols: UInt16, rows: UInt16) {
        let c = controller(for: id)
        c.beginAttach()
        return c.gridSize
    }

    public func attachSucceeded(_ id: String, sentSize: (cols: UInt16, rows: UInt16)? = nil) {
        controller(for: id).attachSucceeded(sentSize: sentSize)
    }

    public func attachFailed(_ id: String, error: Error) {
        logger.error("Attach failed for \(id, privacy: .public): \(String(describing: error), privacy: .public)")
        sessions[id]?.streamState = .closed
    }

    public func feed(sessionId: String, data: Data, isReplay: Bool = false) {
        let c = controller(for: sessionId)
        c.feed(data, isReplay: isReplay)
        if !isReplay, sessionId != visibleSessionId, !unreadSessionIds.contains(sessionId) {
            unreadSessionIds.insert(sessionId)
        }
    }

    public func removeSession(id: String) {
        sessions.removeValue(forKey: id)?.view.removeFromSuperview()
        unreadSessionIds.remove(id)
        if visibleSessionId == id { visibleSessionId = nil }
    }

    public func connectionLost() {
        for c in sessions.values { c.streamState = .closed }
    }

    public func clear() {
        for c in sessions.values { c.view.removeFromSuperview() }
        sessions.removeAll()
        visibleSessionId = nil
        visibleGrid = nil
        unreadSessionIds.removeAll()
    }

    public func setVisible(_ id: String?) {
        visibleSessionId = id
        if let id { unreadSessionIds.remove(id) }
        updateVisibleGrid()
    }

    public func updateViewportSize(_ size: CGSize) {
        guard size.width > 0, size.height > 0 else { return }
        viewportSize = size
    }

    public func setFontSize(_ size: CGFloat, applyToAll: Bool) {
        let clamped = MevTerminalFont.clamp(size.rounded())
        if clamped != fontSize {
            fontSize = clamped
            defaults.set(Double(clamped), forKey: fontSizeStorageKey)
        }
        let font = MevTerminalFont.font(size: clamped, family: fontFamily)
        if applyToAll {
            sessions.values.forEach { $0.applyFont(font) }
        } else if let id = visibleSessionId {
            sessions[id]?.applyFont(font)
        }
    }

    public func setAppearance(theme: MevTerminalTheme, fontSize size: CGFloat, fontFamily family: String) {
        let clamped = MevTerminalFont.clamp(size)
        let fontChanged = clamped != fontSize || family != fontFamily
        fontSize = clamped
        fontFamily = family
        currentTheme = theme
        let font = MevTerminalFont.font(size: clamped, family: family)
        for c in sessions.values {
            if fontChanged { c.applyFont(font) }
            c.applyTheme(theme)
        }
        NotificationCenter.default.post(name: .mevTerminalThemeDidChange, object: nil)
    }

    public func clearScreen(_ id: String) {
        guard let c = sessions[id] else { return }
        c.view.getTerminal().resetToInitialState()
        sendInput(id, [0x0C])
    }

    fileprivate func gridSettled(_ controller: MevSwiftTermController) {
        if controller.id == visibleSessionId { updateVisibleGrid() }
    }

    private func updateVisibleGrid() {
        let grid = visibleSessionId.flatMap { sessions[$0] }.map(\.gridSize)
        if grid?.cols != visibleGrid?.cols || grid?.rows != visibleGrid?.rows {
            visibleGrid = grid
        }
    }

    private static var systemIsDark: Bool {
        #if os(iOS)
        UITraitCollection.current.userInterfaceStyle == .dark
        #else
        NSApp?.effectiveAppearance.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua
        #endif
    }
}

/// One session's `SwiftTerm.TerminalView` and delegate plumbing.
@MainActor
public final class MevSwiftTermController: NSObject, @preconcurrency SwiftTerm.TerminalViewDelegate {
    public let id: String
    public let view: SwiftTerm.TerminalView
    public var streamState: MevSwiftTermSessionManager.StreamState = .idle

    private weak var manager: MevSwiftTermSessionManager?
    private var hasContent = false
    private var replaying = false
    private var lastSentSize: (cols: UInt16, rows: UInt16)?
    private var pendingResize: Task<Void, Never>?
    private var clipboardApproved = false

    public init(
        id: String,
        manager: MevSwiftTermSessionManager,
        frame: CGRect,
        font: MevPlatformFont,
        theme: MevTerminalTheme,
        scrollbackLines: Int = 10_000
    ) {
        self.id = id
        self.manager = manager
        self.view = SwiftTerm.TerminalView(frame: frame)
        super.init()
        view.font = font
        view.getTerminal().changeHistorySize(scrollbackLines)
        view.terminalDelegate = self
        #if os(iOS)
        view.inputAccessoryView = nil
        view.optionAsMetaKey = true
        view.autocorrectionType = .no
        view.autocapitalizationType = .none
        view.smartQuotesType = .no
        view.smartDashesType = .no
        #endif
        theme.apply(to: view)
    }

    public var gridSize: (cols: UInt16, rows: UInt16) {
        let terminal = view.getTerminal()
        return (UInt16(clamping: terminal.cols), UInt16(clamping: terminal.rows))
    }

    public var hasUsableGrid: Bool {
        let size = gridSize
        return size.cols >= MevSwiftTermSessionManager.minimumGrid.cols
            && size.rows >= MevSwiftTermSessionManager.minimumGrid.rows
    }

    public func feed(_ data: Data, isReplay: Bool = false) {
        hasContent = true
        replaying = isReplay
        defer { replaying = false }
        data.withUnsafeBytes { raw in
            view.feed(byteArray: ArraySlice(raw.bindMemory(to: UInt8.self)))
        }
    }

    public func beginAttach() {
        if hasContent {
            view.getTerminal().resetToInitialState()
            hasContent = false
        }
        streamState = .attaching
        lastSentSize = gridSize
    }

    public func attachSucceeded(sentSize: (cols: UInt16, rows: UInt16)? = nil) {
        streamState = .attached
        if let sentSize { lastSentSize = sentSize }
        flushResize()
    }

    public func applyFont(_ font: MevPlatformFont) {
        if view.font != font { view.font = font }
    }

    public func applyTheme(_ theme: MevTerminalTheme) {
        theme.apply(to: view)
    }

    private func flushResize() {
        pendingResize?.cancel()
        pendingResize = nil
        manager?.gridSettled(self)
        guard streamState == .attached, hasUsableGrid else { return }
        let size = gridSize
        if let last = lastSentSize, last == size { return }
        lastSentSize = size
        manager?.sendResize(id, size.cols, size.rows)
    }

    // MARK: TerminalViewDelegate

    public func send(source: SwiftTerm.TerminalView, data: ArraySlice<UInt8>) {
        guard !replaying, streamState == .attached || streamState == .attaching else { return }
        manager?.sendInput(id, Array(data))
    }

    public func sizeChanged(source: SwiftTerm.TerminalView, newCols: Int, newRows: Int) {
        pendingResize?.cancel()
        pendingResize = Task { @MainActor [weak self] in
            try? await Task.sleep(for: .milliseconds(120))
            guard !Task.isCancelled else { return }
            self?.flushResize()
        }
    }

    public func setTerminalTitle(source: SwiftTerm.TerminalView, title: String) {
        guard !title.isEmpty else { return }
        manager?.onTitleChanged(id, title)
    }

    public func hostCurrentDirectoryUpdate(source: SwiftTerm.TerminalView, directory: String?) {
        guard let dir = directory, !dir.isEmpty else { return }
        let path = URL(string: dir).flatMap { $0.scheme == "file" ? $0.path : nil } ?? dir
        manager?.onCwdChanged(id, path)
    }

    public func scrolled(source: SwiftTerm.TerminalView, position: Double) {}
    public func rangeChanged(source: SwiftTerm.TerminalView, startY: Int, endY: Int) {}
    public func iTermContent(source: SwiftTerm.TerminalView, content: ArraySlice<UInt8>) {}

    public func bell(source: SwiftTerm.TerminalView) {
        MevHaptics.bell()
    }

    public func clipboardCopy(source: SwiftTerm.TerminalView, content: Data) {
        guard let text = String(data: content, encoding: .utf8), !text.isEmpty else { return }
        if clipboardApproved {
            MevPasteboard.copy(text)
            return
        }
        #if os(iOS)
        guard let presenter = source.window?.rootViewController?.topmostPresented else { return }
        let alert = UIAlertController(
            title: "Allow Clipboard Access?",
            message: "A program in this terminal session wants to copy text to your clipboard.",
            preferredStyle: .alert
        )
        alert.addAction(UIAlertAction(title: "Don't Allow", style: .cancel))
        alert.addAction(UIAlertAction(title: "Allow", style: .default) { [weak self] _ in
            self?.clipboardApproved = true
            MevPasteboard.copy(text)
        })
        presenter.present(alert, animated: true)
        #else
        let alert = NSAlert()
        alert.messageText = "Allow the host to copy to your clipboard?"
        alert.informativeText = "A program in this terminal wants to put \(text.count) characters on the clipboard."
        alert.addButton(withTitle: "Allow")
        alert.addButton(withTitle: "Don’t Allow")
        alert.showsSuppressionButton = true
        alert.suppressionButton?.title = "Allow for this session without asking"
        guard alert.runModal() == .alertFirstButtonReturn else { return }
        clipboardApproved = alert.suppressionButton?.state == .on
        MevPasteboard.copy(text)
        #endif
    }

    public func requestOpenLink(source: SwiftTerm.TerminalView, link: String, params: [String: String]) {
        guard let url = URL(string: link), let scheme = url.scheme?.lowercased() else { return }
        if scheme == "http" || scheme == "https" {
            MevPlatformSystem.open(url)
            return
        }
        #if os(iOS)
        guard let presenter = source.window?.rootViewController?.topmostPresented else { return }
        let alert = UIAlertController(
            title: "Open Link?",
            message: "The remote terminal wants to open \(url.absoluteString)",
            preferredStyle: .alert
        )
        alert.addAction(UIAlertAction(title: "Cancel", style: .cancel))
        alert.addAction(UIAlertAction(title: "Open", style: .default) { _ in MevPlatformSystem.open(url) })
        presenter.present(alert, animated: true)
        #else
        let alert = NSAlert()
        alert.messageText = "Open Link?"
        alert.informativeText = "The remote terminal wants to open \(url.absoluteString)"
        alert.addButton(withTitle: "Open")
        alert.addButton(withTitle: "Cancel")
        if alert.runModal() == .alertFirstButtonReturn {
            MevPlatformSystem.open(url)
        }
        #endif
    }
}

#if os(iOS)
private extension UIViewController {
    var topmostPresented: UIViewController {
        presentedViewController?.topmostPresented ?? self
    }
}
#endif
