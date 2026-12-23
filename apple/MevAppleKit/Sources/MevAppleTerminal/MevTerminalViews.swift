import MevApplePlatform
import MevAppleSwiftUI
import SwiftUI

/// Tab descriptor for `MevTerminalTabBar`.
public struct MevTerminalTab: Identifiable, Equatable, Sendable {
    public let id: String
    public let label: String
    public let running: Bool
    public let active: Bool
    public let unread: Bool

    public init(id: String, label: String, running: Bool = true, active: Bool = false, unread: Bool = false) {
        self.id = id
        self.label = label
        self.running = running
        self.active = active
        self.unread = unread
    }
}

/// Horizontal scrollable tab bar for terminal sessions.
public struct MevTerminalTabBar: View {
    public let tabs: [MevTerminalTab]
    public let onSelect: (String) -> Void
    public var onClose: ((String) -> Void)?

    public init(
        tabs: [MevTerminalTab],
        onSelect: @escaping (String) -> Void,
        onClose: ((String) -> Void)? = nil
    ) {
        self.tabs = tabs
        self.onSelect = onSelect
        self.onClose = onClose
    }

    public var body: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: MevSpacing.xs) {
                ForEach(tabs) { tab in
                    HStack(spacing: MevSpacing.xs) {
                        Circle()
                            .fill(tab.running ? Color.green : Color.secondary)
                            .frame(width: tab.unread ? 8 : 6, height: tab.unread ? 8 : 6)
                        Text(tab.label)
                            .fontWeight(tab.unread ? .semibold : .regular)
                            .lineLimit(1)
                        if let onClose {
                            Button { onClose(tab.id) } label: {
                                Image(systemName: "xmark")
                                    .font(.caption2.weight(.semibold))
                            }
                            .buttonStyle(.plain)
                            .foregroundStyle(.secondary)
                            .accessibilityLabel("Close \(tab.label)")
                        }
                    }
                    .font(.caption)
                    .padding(.horizontal, MevSpacing.s)
                    .padding(.vertical, MevSpacing.xs)
                    .background(
                        tab.active ? Color.accentColor.opacity(0.2) : Color.clear,
                        in: RoundedRectangle(cornerRadius: MevRadius.small, style: .continuous)
                    )
                    .contentShape(Rectangle())
                    .onTapGesture { onSelect(tab.id) }
                    .accessibilityAddTraits(tab.active ? .isSelected : [])
                }
            }
        }
    }
}

/// A styled text run inside a server-emulated terminal row.
public struct MevTerminalSpan: Equatable, Sendable {
    public let text: String
    public let fg: Int32
    public let bg: Int32
    public let bold: Bool
    public let italic: Bool
    public let underline: Bool
    public let inverse: Bool

    public init(
        text: String,
        fg: Int32 = -1,
        bg: Int32 = -1,
        bold: Bool = false,
        italic: Bool = false,
        underline: Bool = false,
        inverse: Bool = false
    ) {
        self.text = text
        self.fg = fg
        self.bg = bg
        self.bold = bold
        self.italic = italic
        self.underline = underline
        self.inverse = inverse
    }
}

/// One row of a server-emulated terminal screen.
public struct MevTerminalLine: Equatable, Sendable {
    public let spans: [MevTerminalSpan]

    public init(spans: [MevTerminalSpan]) {
        self.spans = spans
    }

    public func attributed(fontSize: CGFloat) -> AttributedString {
        var out = AttributedString()
        for span in spans {
            var piece = AttributedString(span.text)
            var fg = MevTerminalPalette.color(for: span.fg)
            var bg = MevTerminalPalette.color(for: span.bg)
            if span.inverse { swap(&fg, &bg) }
            piece.foregroundColor = fg ?? .primary
            if let bg { piece.backgroundColor = bg }
            if span.bold {
                piece.font = .system(size: fontSize, weight: .bold, design: .monospaced)
            }
            if span.italic {
                piece.inlinePresentationIntent = .emphasized
            }
            if span.underline {
                piece.underlineStyle = .single
            }
            out.append(piece)
        }
        return out
    }

    public var plainText: String {
        String(spans.map(\.text).joined().reversed().drop(while: { $0 == " " }).reversed())
    }
}

/// Snapshot of a server-emulated terminal grid.
public struct MevTerminalGridModel: Equatable, Sendable {
    public let id: String
    public let lines: [MevTerminalLine]
    public let rows: Int
    public let cols: Int
    public let cursorRow: Int
    public let cursorCol: Int
    public let cursorVisible: Bool
    public let scrollbackOffset: Int
    public let scrollbackMax: Int
    public let exited: Bool
    public let exitedLabel: String

    public init(
        id: String,
        lines: [MevTerminalLine],
        rows: Int,
        cols: Int,
        cursorRow: Int = 0,
        cursorCol: Int = 0,
        cursorVisible: Bool = true,
        scrollbackOffset: Int = 0,
        scrollbackMax: Int = 0,
        exited: Bool = false,
        exitedLabel: String = "Process exited"
    ) {
        self.id = id
        self.lines = lines
        self.rows = rows
        self.cols = cols
        self.cursorRow = cursorRow
        self.cursorCol = cursorCol
        self.cursorVisible = cursorVisible
        self.scrollbackOffset = scrollbackOffset
        self.scrollbackMax = scrollbackMax
        self.exited = exited
        self.exitedLabel = exitedLabel
    }

    public var plainText: String {
        lines.map(\.plainText).reversed().drop(while: \.isEmpty).reversed().joined(separator: "\n")
    }
}

/// Read/display renderer for a server-emulated terminal grid, reporting
/// computed `(rows, cols)` changes as the container resizes.
public struct MevTerminalGridView: View {
    public let model: MevTerminalGridModel
    public var fontSize: CGFloat
    public var focused: Bool
    public var inset: CGFloat
    public var onResize: ((_ rows: Int, _ cols: Int) -> Void)?
    public var onJumpToLive: (() -> Void)?

    public init(
        model: MevTerminalGridModel,
        fontSize: CGFloat = MevTerminalFont.defaultSize,
        focused: Bool = false,
        inset: CGFloat = MevSpacing.tight,
        onResize: ((_ rows: Int, _ cols: Int) -> Void)? = nil,
        onJumpToLive: (() -> Void)? = nil
    ) {
        self.model = model
        self.fontSize = fontSize
        self.focused = focused
        self.inset = inset
        self.onResize = onResize
        self.onJumpToLive = onJumpToLive
    }

    public var body: some View {
        let font = MevTerminalFont.font(size: fontSize)
        let cell = MevTerminalFont.cellSize(for: font)
        GeometryReader { geo in
            ZStack(alignment: .topLeading) {
                #if os(iOS)
                Color(uiColor: .systemBackground)
                #else
                Color(nsColor: .textBackgroundColor)
                #endif

                VStack(alignment: .leading, spacing: 0) {
                    ForEach(Array(model.lines.enumerated()), id: \.offset) { _, line in
                        Text(line.attributed(fontSize: fontSize))
                            .font(Font(font))
                            .frame(height: cell.height, alignment: .leading)
                            .fixedSize()
                    }
                }
                .padding(inset)

                if model.cursorVisible {
                    Rectangle()
                        .fill(Color.accentColor.opacity(focused ? 0.7 : 0.35))
                        .frame(width: cell.width, height: cell.height)
                        .offset(
                            x: inset + CGFloat(model.cursorCol) * cell.width,
                            y: inset + CGFloat(model.cursorRow) * cell.height
                        )
                }

                if model.scrollbackOffset > 0, let onJumpToLive {
                    Button(action: onJumpToLive) {
                        Label(
                            "\(model.scrollbackOffset) of \(max(model.scrollbackMax, model.scrollbackOffset)) lines back",
                            systemImage: "arrow.down.to.line"
                        )
                        .font(.caption.weight(.medium))
                        .padding(.horizontal, MevSpacing.m)
                        .frame(minHeight: MevSize.chip)
                        .mevGlassPill()
                    }
                    .buttonStyle(.plain)
                    .padding(MevSpacing.s)
                    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottom)
                }

                if model.exited {
                    Text(model.exitedLabel)
                        .font(.caption)
                        .padding(.horizontal, MevSpacing.m)
                        .frame(minHeight: MevSize.chip)
                        .mevGlassPill(interactive: false)
                        .padding(MevSpacing.s)
                        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottomTrailing)
                }
            }
            .clipped()
            .onAppear { notifyResize(size: geo.size, cell: cell) }
            .onChange(of: geo.size) { _, newSize in notifyResize(size: newSize, cell: cell) }
            .onChange(of: fontSize) { _, _ in notifyResize(size: geo.size, cell: cell) }
        }
    }

    private func notifyResize(size: CGSize, cell: CGSize) {
        guard let onResize, size.width.isFinite, size.height.isFinite, cell.width > 0, cell.height > 0 else { return }
        let cols = Int(min(max(10, (size.width - 2 * inset) / cell.width), 1000))
        let rows = Int(min(max(2, (size.height - 2 * inset) / cell.height), 500))
        if cols != model.cols || rows != model.rows {
            onResize(rows, cols)
        }
    }
}
