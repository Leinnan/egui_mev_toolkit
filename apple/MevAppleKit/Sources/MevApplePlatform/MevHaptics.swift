#if canImport(UIKit)
import UIKit
#else
import AppKit
#endif

/// Cross-platform tactile feedback (iOS haptics) and attention/badge helpers (macOS).
@MainActor
public enum MevHaptics {
    public enum ImpactStyle: Sendable {
        case light, medium, heavy
    }

    public enum NotificationType: Sendable {
        case success, warning, error
    }

    public static func impact(_ style: ImpactStyle = .light) {
        #if os(iOS)
        let uiStyle: UIImpactFeedbackGenerator.FeedbackStyle = switch style {
        case .light: .light
        case .medium: .medium
        case .heavy: .heavy
        }
        UIImpactFeedbackGenerator(style: uiStyle).impactOccurred()
        #endif
    }

    public static func selection() {
        #if os(iOS)
        UISelectionFeedbackGenerator().selectionChanged()
        #endif
    }

    public static func notify(_ type: NotificationType) {
        #if os(iOS)
        let uiType: UINotificationFeedbackGenerator.FeedbackType = switch type {
        case .success: .success
        case .warning: .warning
        case .error: .error
        }
        UINotificationFeedbackGenerator().notificationOccurred(uiType)
        #endif
    }

    /// Notify the user that something needs attention (warning haptic on iOS,
    /// informational Dock bounce on macOS when inactive).
    public static func needsAttention() {
        #if os(iOS)
        UINotificationFeedbackGenerator().notificationOccurred(.warning)
        #else
        if let app = NSApp, !app.isActive {
            app.requestUserAttention(.informationalRequest)
        }
        #endif
    }

    /// Ring a subtle terminal bell (medium haptic on iOS, beep + Dock bounce on macOS).
    public static func bell() {
        #if os(iOS)
        UIImpactFeedbackGenerator(style: .medium).impactOccurred()
        #else
        NSSound.beep()
        if let app = NSApp, !app.isActive {
            app.requestUserAttention(.informationalRequest)
        }
        #endif
    }

    /// Update the Dock icon badge count on macOS (no-op on iOS).
    public static func setAttentionBadge(_ count: Int) {
        #if os(macOS)
        NSApp?.dockTile.badgeLabel = count > 0 ? "\(count)" : nil
        #endif
    }
}
