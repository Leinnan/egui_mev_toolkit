import SwiftUI
#if canImport(UIKit)
import UIKit
#else
import AppKit
#endif

/// Reduce-Motion-aware animation presets, transitions, and helpers.
@MainActor
public enum MevAnimation {
    public static var reduceMotion: Bool {
        #if os(iOS)
        UIAccessibility.isReduceMotionEnabled
        #else
        NSWorkspace.shared.accessibilityDisplayShouldReduceMotion
        #endif
    }

    public static let fastDuration: Double = 0.15
    public static let standardDuration: Double = 0.25
    public static let slowDuration: Double = 0.35

    public static var snappy: Animation? {
        reduceMotion ? nil : .interactiveSpring(response: 0.25, dampingFraction: 0.85)
    }

    public static var smooth: Animation? {
        reduceMotion ? nil : .spring(duration: 0.3, bounce: 0.1)
    }

    public static var bouncy: Animation? {
        reduceMotion ? nil : .spring(duration: 0.35, bounce: 0.2)
    }

    public static var fast: Animation? {
        reduceMotion ? nil : .easeInOut(duration: fastDuration)
    }

    public static var standard: Animation? {
        reduceMotion ? nil : .easeInOut(duration: standardDuration)
    }

    public static var slow: Animation? {
        reduceMotion ? nil : .easeInOut(duration: slowDuration)
    }

    public static var slideUp: AnyTransition {
        reduceMotion
            ? .opacity
            : .asymmetric(
                insertion: .move(edge: .bottom).combined(with: .opacity),
                removal: .opacity
            )
    }

    public static var bannerFromTop: AnyTransition {
        reduceMotion ? .opacity : .move(edge: .top).combined(with: .opacity)
    }

    public static var slideFromBottom: AnyTransition {
        reduceMotion ? .opacity : .move(edge: .bottom).combined(with: .opacity)
    }

    public static var scaleAndFade: AnyTransition {
        reduceMotion ? .opacity : .scale(scale: 0.92).combined(with: .opacity)
    }

    public static var popIn: AnyTransition {
        reduceMotion ? .opacity : .scale(scale: 0.6).combined(with: .opacity)
    }

    public static func conditional(_ animation: Animation) -> Animation? {
        reduceMotion ? nil : animation
    }

    public static func withConditional(_ animation: Animation? = nil, body: () -> Void) {
        if reduceMotion {
            body()
        } else {
            withAnimation(animation ?? .spring(duration: 0.3, bounce: 0.1), body)
        }
    }

    public static func staggered(index: Int, base: Animation? = nil, delay: Double = 0.04) -> Animation? {
        guard !reduceMotion else { return nil }
        return (base ?? .spring(duration: 0.3, bounce: 0.1)).delay(Double(index) * delay)
    }
}

/// Subtle press-down scale feedback respecting Reduce Motion.
public struct MevScaleButtonStyle: ButtonStyle {
    public init() {}

    public func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .scaleEffect(configuration.isPressed ? 0.97 : 1.0)
            .animation(MevAnimation.snappy, value: configuration.isPressed)
    }
}

public extension View {
    /// Subtle fade + vertical settle on appear, skipped when Reduce Motion is enabled.
    func mevFadeInOnAppear(delay: Double = 0, duration: Double = 0.3) -> some View {
        modifier(MevFadeInModifier(delay: delay, duration: duration))
    }
}

private struct MevFadeInModifier: ViewModifier {
    let delay: Double
    let duration: Double
    @State private var isVisible = false

    func body(content: Content) -> some View {
        content
            .opacity(isVisible ? 1 : 0)
            .offset(y: isVisible ? 0 : 6)
            .onAppear {
                guard !MevAnimation.reduceMotion else {
                    isVisible = true
                    return
                }
                withAnimation(.easeOut(duration: duration).delay(delay)) {
                    isVisible = true
                }
            }
    }
}
