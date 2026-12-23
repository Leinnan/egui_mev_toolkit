import SwiftUI
#if canImport(UIKit)
import UIKit
#else
import AppKit
#endif

/// Shared spacing scale on a 4 pt grid.
public enum MevSpacing {
    public static let xxs: CGFloat = 2
    public static let xs: CGFloat = 4
    public static let tight: CGFloat = 6
    public static let s: CGFloat = 8
    public static let m: CGFloat = 12
    public static let l: CGFloat = 16
    public static let xl: CGFloat = 24
    public static let xxl: CGFloat = 32
    public static let xxxl: CGFloat = 48
}

/// Shared corner radius scale (use with `.continuous` style).
public enum MevRadius {
    #if os(iOS)
    public static let small: CGFloat = 8
    public static let control: CGFloat = 12
    public static let card: CGFloat = 20
    public static let sheet: CGFloat = 28
    #else
    public static let small: CGFloat = 6
    public static let control: CGFloat = 8
    public static let card: CGFloat = 12
    public static let sheet: CGFloat = 16
    #endif
    public static let bubble: CGFloat = 20
}

/// Shared fixed sizes for hit targets, icon columns, dots, and placeholders.
public enum MevSize {
    #if os(iOS)
    public static let minTap: CGFloat = 44
    #else
    public static let minTap: CGFloat = 28
    #endif
    public static let chip: CGFloat = 36
    public static let rowIcon: CGFloat = 20
    public static let listIcon: CGFloat = 28
    public static let chevron: CGFloat = 12
    public static let dot: CGFloat = 8
    public static let iconButton: CGFloat = 28
    public static let iconButtonCompact: CGFloat = 22
    public static let placeholderPanel: CGFloat = 40
    public static let placeholderHero: CGFloat = 64
}

/// Semantic status tone shared by badges, callouts, and connection indicators.
public enum MevStatusTone: Equatable, Sendable {
    case online
    case info
    case warning
    case error
    case idle
    case busy

    public var color: Color {
        switch self {
        case .online: .green
        case .info: .blue
        case .warning: .orange
        case .error: .red
        case .idle: .secondary
        case .busy: .accentColor
        }
    }
}

public extension Color {
    /// Page background behind grouped content.
    static var mevGroupedBackground: Color {
        #if os(iOS)
        Color(.systemGroupedBackground)
        #else
        Color(nsColor: .windowBackgroundColor)
        #endif
    }

    /// Card background layered on `mevGroupedBackground`.
    static var mevSecondaryGroupedBackground: Color {
        #if os(iOS)
        Color(.secondarySystemGroupedBackground)
        #else
        Color(nsColor: .controlBackgroundColor)
        #endif
    }

    /// Low-emphasis fill for placeholder tiles and inactive glyph wells.
    static var mevTertiaryFill: Color {
        #if os(iOS)
        Color(.tertiarySystemFill)
        #else
        Color(nsColor: .tertiarySystemFill)
        #endif
    }

    /// Hairline separator color.
    static var mevSeparator: Color {
        #if os(iOS)
        Color(.separator)
        #else
        Color(nsColor: .separatorColor)
        #endif
    }
}
