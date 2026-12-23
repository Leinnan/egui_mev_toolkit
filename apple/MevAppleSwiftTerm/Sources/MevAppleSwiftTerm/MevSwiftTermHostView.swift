import MevAppleTerminal
import SwiftTerm
import SwiftUI
#if os(iOS)
import GameController
import UIKit

/// SwiftUI host view wrapping a persistent `SwiftTerm.TerminalView` on iOS.
public struct MevSwiftTermHostView: UIViewRepresentable {
    public let sessionId: String
    public let sessionManager: MevSwiftTermSessionManager
    public let isActive: Bool

    public init(sessionId: String, sessionManager: MevSwiftTermSessionManager, isActive: Bool = true) {
        self.sessionId = sessionId
        self.sessionManager = sessionManager
        self.isActive = isActive
    }

    public func makeUIView(context: Context) -> Container {
        Container(sessionManager: sessionManager)
    }

    public func updateUIView(_ container: Container, context: Context) {
        container.show(sessionManager.controller(for: sessionId))
        container.isTabActive = isActive
        container.applyFocus()
    }

    public static func dismantleUIView(_ container: Container, coordinator: ()) {
        container.detachCurrent()
    }

    public final class Container: UIView, UIGestureRecognizerDelegate {
        var isTabActive = false
        private let sessionManager: MevSwiftTermSessionManager
        private weak var current: MevSwiftTermController?
        private var pinchStartSize: CGFloat = MevTerminalFont.defaultSize

        init(sessionManager: MevSwiftTermSessionManager) {
            self.sessionManager = sessionManager
            super.init(frame: .zero)
            clipsToBounds = true
            let tap = UITapGestureRecognizer(target: self, action: #selector(handleTap))
            tap.cancelsTouchesInView = false
            tap.delegate = self
            addGestureRecognizer(tap)
            let pinch = UIPinchGestureRecognizer(target: self, action: #selector(handlePinch(_:)))
            pinch.delegate = self
            addGestureRecognizer(pinch)
        }

        @available(*, unavailable)
        required init?(coder: NSCoder) { fatalError() }

        func show(_ controller: MevSwiftTermController) {
            guard current !== controller else { return }
            if let prev = current, prev.view.superview === self {
                if prev.view.isFirstResponder { _ = prev.view.resignFirstResponder() }
                prev.view.removeFromSuperview()
            }
            current = controller
            let v = controller.view
            v.removeFromSuperview()
            v.frame = bounds
            v.autoresizingMask = [.flexibleWidth, .flexibleHeight]
            addSubview(v)
            controller.applyTheme(sessionManager.currentTheme)
            backgroundColor = v.nativeBackgroundColor
            sessionManager.setVisible(controller.id)
        }

        func detachCurrent() {
            guard let current else { return }
            if current.view.isFirstResponder { _ = current.view.resignFirstResponder() }
            if current.view.superview === self { current.view.removeFromSuperview() }
            self.current = nil
            sessionManager.setVisible(nil)
        }

        public override func layoutSubviews() {
            super.layoutSubviews()
            sessionManager.updateViewportSize(bounds.size)
        }

        func applyFocus() {
            guard let view = current?.view else { return }
            let wants = sessionManager.focusController.shouldFocus(isActive: isTabActive)
            if wants && window != nil && !view.isFirstResponder {
                _ = view.becomeFirstResponder()
            } else if !wants && view.isFirstResponder {
                _ = view.resignFirstResponder()
            }
        }

        @objc private func handleTap() {
            guard let view = current?.view, !view.isFirstResponder, !view.selectionActive else { return }
            sessionManager.focusController.requestKeyboard()
            applyFocus()
        }

        @objc private func handlePinch(_ gesture: UIPinchGestureRecognizer) {
            switch gesture.state {
            case .began: pinchStartSize = sessionManager.fontSize
            case .changed: sessionManager.setFontSize(pinchStartSize * gesture.scale, applyToAll: false)
            case .ended, .cancelled: sessionManager.setFontSize(pinchStartSize * gesture.scale, applyToAll: true)
            default: break
            }
        }

        public func gestureRecognizer(
            _ gestureRecognizer: UIGestureRecognizer,
            shouldRecognizeSimultaneouslyWith otherGestureRecognizer: UIGestureRecognizer
        ) -> Bool { true }
    }
}
#else
import AppKit

/// SwiftUI host view wrapping a persistent `SwiftTerm.TerminalView` on macOS.
public struct MevSwiftTermHostView: NSViewRepresentable {
    public let sessionId: String
    public let sessionManager: MevSwiftTermSessionManager
    public let isActive: Bool

    public init(sessionId: String, sessionManager: MevSwiftTermSessionManager, isActive: Bool = true) {
        self.sessionId = sessionId
        self.sessionManager = sessionManager
        self.isActive = isActive
    }

    public func makeNSView(context: Context) -> Container {
        Container(sessionManager: sessionManager)
    }

    public func updateNSView(_ container: Container, context: Context) {
        container.show(sessionManager.controller(for: sessionId), focus: isActive)
    }

    public static func dismantleNSView(_ container: Container, coordinator: ()) {
        container.detachCurrent()
    }

    public final class Container: NSView {
        private let sessionManager: MevSwiftTermSessionManager
        private weak var current: MevSwiftTermController?
        private var wasActive = false

        init(sessionManager: MevSwiftTermSessionManager) {
            self.sessionManager = sessionManager
            super.init(frame: .zero)
        }

        @available(*, unavailable)
        required init?(coder: NSCoder) { fatalError() }

        func show(_ controller: MevSwiftTermController, focus: Bool) {
            let switched = current !== controller
            if switched {
                if let prev = current, prev.view.superview === self {
                    prev.view.removeFromSuperview()
                }
                current = controller
                let v = controller.view
                v.removeFromSuperview()
                v.autoresizingMask = []
                if !bounds.isEmpty { v.frame = bounds }
                addSubview(v)
                let id = controller.id
                DispatchQueue.main.async { [weak self] in
                    guard let self, self.current?.id == id else { return }
                    self.sessionManager.setVisible(id)
                }
            }
            if focus && (switched || !wasActive), let view = current?.view, let window {
                let focused = (window.firstResponder as? NSView)?.isDescendant(of: view) ?? false
                if !focused { window.makeFirstResponder(view) }
            }
            wasActive = focus
        }

        func detachCurrent() {
            guard let current else { return }
            if current.view.superview === self { current.view.removeFromSuperview() }
            self.current = nil
            sessionManager.setVisible(nil)
        }

        public override func layout() {
            super.layout()
            guard !bounds.isEmpty else { return }
            sessionManager.updateViewportSize(bounds.size)
            if let view = current?.view, view.frame != bounds {
                view.frame = bounds
            }
        }
    }
}
#endif
