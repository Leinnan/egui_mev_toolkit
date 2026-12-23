import Foundation
import GameController
#if os(iOS)
import UIKit
#endif

/// Tracks whether a terminal should take keyboard focus:
/// - on iPad/iPhone with a hardware keyboard connected, focuses automatically
///   unless the user explicitly dismissed the keyboard;
/// - without a hardware keyboard, stays unfocused until tapped.
@MainActor
public final class MevTerminalFocusController {
    public private(set) var softKeyboardRequested = false
    public private(set) var keyboardDismissedByUser = false

    public init() {}

    public var hasHardwareKeyboard: Bool {
        #if os(iOS)
        GCKeyboard.coalesced != nil
        #else
        true
        #endif
    }

    public func requestKeyboard() {
        softKeyboardRequested = true
        keyboardDismissedByUser = false
    }

    public func dismissKeyboard() {
        softKeyboardRequested = false
        keyboardDismissedByUser = true
    }

    public func shouldFocus(isActive: Bool, readOnly: Bool = false) -> Bool {
        guard isActive, !readOnly else { return false }
        return softKeyboardRequested || (hasHardwareKeyboard && !keyboardDismissedByUser)
    }
}

#if os(iOS)
/// Callback-driven iOS extra-keys row above the software keyboard.
/// Works identically with SwiftTerm or server-emulated `UIKeyInput` terminals.
public final class MevTerminalKeyBar: UIInputView, UIInputViewAudioFeedback {
    public enum Key: Hashable, Sendable {
        case esc, ctrl, alt, tab, interrupt
        case up, down, left, right
        case home, end, pageUp, pageDown
        case text(String)
        case paste
    }

    public static let defaultKeys: [Key] = [
        .esc, .ctrl, .alt, .tab, .interrupt,
        .left, .down, .up, .right,
        .text("|"), .text("~"), .text("/"), .text("-"),
        .home, .end, .pageUp, .pageDown,
        .paste,
    ]

    public var onKey: (Key, _ ctrl: Bool, _ alt: Bool) -> Void = { _, _, _ in }
    public var onHideKeyboard: () -> Void = {}
    public var onModifierChanged: ((_ ctrl: Bool, _ alt: Bool) -> Void)?

    public private(set) var ctrlActive = false
    public private(set) var altActive = false

    private let keys: [Key]
    private let scrollView = UIScrollView()
    private let stack = UIStackView()
    private var ctrlButton: UIButton?
    private var altButton: UIButton?
    private var repeatTimer: Timer?

    public init(keys: [Key] = MevTerminalKeyBar.defaultKeys) {
        self.keys = keys
        super.init(frame: CGRect(x: 0, y: 0, width: 0, height: 44), inputViewStyle: .keyboard)
        allowsSelfSizing = true
        build()
        registerForTraitChanges([UITraitHorizontalSizeClass.self]) { (bar: MevTerminalKeyBar, _) in
            bar.invalidateIntrinsicContentSize()
        }
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        fatalError("init(coder:) is not supported")
    }

    public override var intrinsicContentSize: CGSize {
        CGSize(width: UIView.noIntrinsicMetric, height: traitCollection.horizontalSizeClass == .regular ? 52 : 44)
    }

    public var enableInputClicksWhenVisible: Bool { true }

    public func setModifiers(ctrl: Bool, alt: Bool) {
        ctrlActive = ctrl
        altActive = alt
        style(ctrlButton, active: ctrl)
        style(altButton, active: alt)
    }

    public func clearModifiers() {
        guard ctrlActive || altActive else { return }
        setModifiers(ctrl: false, alt: false)
        onModifierChanged?(false, false)
    }

    private func build() {
        scrollView.showsHorizontalScrollIndicator = false
        scrollView.alwaysBounceHorizontal = true
        scrollView.translatesAutoresizingMaskIntoConstraints = false
        addSubview(scrollView)

        stack.axis = .horizontal
        stack.spacing = 6
        stack.alignment = .fill
        stack.translatesAutoresizingMaskIntoConstraints = false
        scrollView.addSubview(stack)

        for key in keys {
            let button = makeButton(for: key)
            stack.addArrangedSubview(button)
            if key == .ctrl { ctrlButton = button }
            if key == .alt { altButton = button }
        }

        let hide = makeButton(symbol: "keyboard.chevron.compact.down", label: "Hide keyboard")
        hide.addAction(UIAction { [weak self] _ in self?.onHideKeyboard() }, for: .touchUpInside)
        hide.translatesAutoresizingMaskIntoConstraints = false
        addSubview(hide)

        NSLayoutConstraint.activate([
            scrollView.leadingAnchor.constraint(equalTo: safeAreaLayoutGuide.leadingAnchor, constant: 6),
            scrollView.topAnchor.constraint(equalTo: topAnchor, constant: 6),
            scrollView.bottomAnchor.constraint(equalTo: bottomAnchor, constant: -6),
            scrollView.trailingAnchor.constraint(equalTo: hide.leadingAnchor, constant: -6),

            stack.leadingAnchor.constraint(equalTo: scrollView.contentLayoutGuide.leadingAnchor),
            stack.trailingAnchor.constraint(equalTo: scrollView.contentLayoutGuide.trailingAnchor),
            stack.topAnchor.constraint(equalTo: scrollView.contentLayoutGuide.topAnchor),
            stack.bottomAnchor.constraint(equalTo: scrollView.contentLayoutGuide.bottomAnchor),
            stack.heightAnchor.constraint(equalTo: scrollView.frameLayoutGuide.heightAnchor),

            hide.trailingAnchor.constraint(equalTo: safeAreaLayoutGuide.trailingAnchor, constant: -6),
            hide.topAnchor.constraint(equalTo: topAnchor, constant: 6),
            hide.bottomAnchor.constraint(equalTo: bottomAnchor, constant: -6),
            hide.widthAnchor.constraint(greaterThanOrEqualToConstant: 44),
        ])
    }

    private func makeButton(for key: Key) -> UIButton {
        let button: UIButton = switch key {
        case .esc: makeButton(title: "esc", label: "Escape")
        case .ctrl: makeButton(title: "ctrl", label: "Control")
        case .alt: makeButton(title: "alt", label: "Option")
        case .tab: makeButton(title: "tab", label: "Tab")
        case .interrupt: makeButton(title: "^C", label: "Control C")
        case .up: makeButton(symbol: "arrow.up", label: "Up arrow")
        case .down: makeButton(symbol: "arrow.down", label: "Down arrow")
        case .left: makeButton(symbol: "arrow.left", label: "Left arrow")
        case .right: makeButton(symbol: "arrow.right", label: "Right arrow")
        case .home: makeButton(title: "home", label: "Home")
        case .end: makeButton(title: "end", label: "End")
        case .pageUp: makeButton(title: "pgup", label: "Page up")
        case .pageDown: makeButton(title: "pgdn", label: "Page down")
        case .text(let s): makeButton(title: s, label: s)
        case .paste: makeButton(symbol: "doc.on.clipboard", label: "Paste")
        }

        switch key {
        case .up, .down, .left, .right:
            button.addAction(UIAction { [weak self] _ in self?.beginRepeat(key) }, for: .touchDown)
            for event: UIControl.Event in [.touchUpInside, .touchUpOutside, .touchCancel, .touchDragExit] {
                button.addAction(UIAction { [weak self] _ in self?.endRepeat() }, for: event)
            }
        default:
            button.addAction(UIAction { [weak self] _ in self?.press(key) }, for: .touchUpInside)
        }
        return button
    }

    private func makeButton(title: String? = nil, symbol: String? = nil, label: String) -> UIButton {
        var config: UIButton.Configuration
        if #available(iOS 26.0, *) {
            config = .glass()
        } else {
            config = .filled()
            config.baseBackgroundColor = .tertiarySystemBackground
        }
        config.cornerStyle = .capsule
        config.contentInsets = NSDirectionalEdgeInsets(top: 0, leading: 10, bottom: 0, trailing: 10)
        if let title {
            var attrs = AttributeContainer()
            attrs.font = UIFont.monospacedSystemFont(ofSize: 14, weight: .medium)
            config.attributedTitle = AttributedString(title, attributes: attrs)
        }
        if let symbol {
            config.image = UIImage(
                systemName: symbol,
                withConfiguration: UIImage.SymbolConfiguration(pointSize: 14, weight: .medium)
            )
        }
        config.baseForegroundColor = .label
        let button = UIButton(configuration: config)
        button.accessibilityLabel = label
        button.widthAnchor.constraint(greaterThanOrEqualToConstant: 40).isActive = true
        return button
    }

    private func press(_ key: Key) {
        UIDevice.current.playInputClick()
        switch key {
        case .ctrl:
            setModifiers(ctrl: !ctrlActive, alt: altActive)
            onModifierChanged?(ctrlActive, altActive)
        case .alt:
            setModifiers(ctrl: ctrlActive, alt: !altActive)
            onModifierChanged?(ctrlActive, altActive)
        default:
            let c = ctrlActive
            let a = altActive
            onKey(key, c, a)
            clearModifiers()
        }
    }

    private func beginRepeat(_ key: Key) {
        endRepeat()
        UIDevice.current.playInputClick()
        onKey(key, ctrlActive, altActive)
        let timer = Timer(timeInterval: 0.4, repeats: false) { [weak self] _ in
            MainActor.assumeIsolated {
                guard let self else { return }
                let repeating = Timer(timeInterval: 0.06, repeats: true) { [weak self] _ in
                    MainActor.assumeIsolated {
                        guard let self else { return }
                        self.onKey(key, self.ctrlActive, self.altActive)
                    }
                }
                RunLoop.main.add(repeating, forMode: .common)
                self.repeatTimer = repeating
            }
        }
        RunLoop.main.add(timer, forMode: .common)
        repeatTimer = timer
    }

    private func endRepeat() {
        repeatTimer?.invalidate()
        repeatTimer = nil
        clearModifiers()
    }

    private func style(_ button: UIButton?, active: Bool) {
        guard let button, let current = button.configuration else { return }
        var config: UIButton.Configuration
        if #available(iOS 26.0, *) {
            config = active ? .prominentGlass() : .glass()
        } else {
            config = .filled()
            config.baseBackgroundColor = active ? .tintColor : .tertiarySystemBackground
        }
        config.attributedTitle = current.attributedTitle
        config.image = current.image
        config.cornerStyle = current.cornerStyle
        config.contentInsets = current.contentInsets
        config.baseForegroundColor = active ? .white : .label
        button.configuration = config
        button.accessibilityTraits = active ? [.button, .selected] : .button
        button.accessibilityValue = active ? "On" : "Off"
    }
}
#endif
