import MevApplePlatform
import SwiftUI
#if canImport(UIKit)
import UIKit
#else
import AppKit
#endif

/// Resolves xterm 256-color indices (16 ANSI, 6×6×6 cube, 24 grays) and 24-bit RGB.
public enum MevTerminalPalette {
    private static let ansiRGB: [(Double, Double, Double)] = [
        (0, 0, 0), (0.80, 0.19, 0.19), (0.05, 0.74, 0.47), (0.90, 0.90, 0.06),
        (0.14, 0.45, 0.78), (0.74, 0.25, 0.74), (0.07, 0.66, 0.80), (0.90, 0.90, 0.90),
        (0.40, 0.40, 0.40), (0.95, 0.30, 0.30), (0.14, 0.82, 0.55), (0.96, 0.96, 0.26),
        (0.23, 0.56, 0.92), (0.84, 0.44, 0.84), (0.16, 0.72, 0.86), (1, 1, 1),
    ]

    public static func color(for value: Int32) -> Color? {
        if value < 0 { return nil }
        if value >= 0x100_0000 {
            let rgb = value & 0xFF_FFFF
            return Color(
                red: Double((rgb >> 16) & 0xFF) / 255,
                green: Double((rgb >> 8) & 0xFF) / 255,
                blue: Double(rgb & 0xFF) / 255
            )
        }
        let index = Int(value)
        if index < 16 {
            let (r, g, b) = ansiRGB[index]
            return Color(red: r, green: g, blue: b)
        }
        if index < 232 {
            let n = index - 16
            let level = { (v: Int) in v == 0 ? 0.0 : (Double(v) * 40 + 55) / 255.0 }
            return Color(red: level(n / 36), green: level((n / 6) % 6), blue: level(n % 6))
        }
        if index < 256 {
            let gray = (Double(index - 232) * 10 + 8) / 255.0
            return Color(white: gray)
        }
        return nil
    }
}

/// Complete terminal color scheme (background, foreground, caret, selection, 16 ANSI colors).
public struct MevTerminalTheme: Equatable, Sendable {
    public let backgroundRGB: UInt32
    public let foregroundRGB: UInt32
    public let caretRGB: UInt32
    public let selectionRGB: UInt32
    public let selectionAlpha: Double
    public let ansi: [UInt32]

    public init(
        backgroundRGB: UInt32,
        foregroundRGB: UInt32,
        caretRGB: UInt32,
        selectionRGB: UInt32,
        selectionAlpha: Double = 0.35,
        ansi: [UInt32]
    ) {
        self.backgroundRGB = backgroundRGB
        self.foregroundRGB = foregroundRGB
        self.caretRGB = caretRGB
        self.selectionRGB = selectionRGB
        self.selectionAlpha = selectionAlpha
        self.ansi = ansi
    }

    public static let dark = MevTerminalTheme(
        backgroundRGB: 0x111113,
        foregroundRGB: 0xE6E6E8,
        caretRGB: 0x0A84FF,
        selectionRGB: 0x0A84FF,
        selectionAlpha: 0.35,
        ansi: [
            0x1D1F21, 0xFF5F57, 0x32D74B, 0xFFD60A, 0x0A84FF, 0xBF5AF2, 0x64D2FF, 0xC7C7CC,
            0x636366, 0xFF6961, 0x5EF07A, 0xFFE26A, 0x5EA8FF, 0xDA8FFF, 0x9AE5FF, 0xFFFFFF,
        ]
    )

    public static let light = MevTerminalTheme(
        backgroundRGB: 0xFFFFFF,
        foregroundRGB: 0x1C1C1E,
        caretRGB: 0x007AFF,
        selectionRGB: 0x007AFF,
        selectionAlpha: 0.25,
        ansi: [
            0x1C1C1E, 0xC41A16, 0x1A7F37, 0x946300, 0x0B57D0, 0x8E3FB8, 0x0E7C86, 0x8E8E93,
            0x48484A, 0xE0301E, 0x2DA44E, 0xB08000, 0x2F7AF5, 0xA95BD6, 0x1597A3, 0xAEAEB2,
        ]
    )

    public static let solarized = MevTerminalTheme(
        backgroundRGB: 0x002B36,
        foregroundRGB: 0x93A1A1,
        caretRGB: 0x93A1A1,
        selectionRGB: 0x586E75,
        selectionAlpha: 0.5,
        ansi: [
            0x073642, 0xDC322F, 0x859900, 0xB58900, 0x268BD2, 0xD33682, 0x2AA198, 0xEEE8D5,
            0x586E75, 0xCB4B16, 0x93A1A1, 0x839496, 0x657B83, 0x6C71C4, 0x93A1A1, 0xFDF6E3,
        ]
    )

    public static let highContrast = MevTerminalTheme(
        backgroundRGB: 0x000000,
        foregroundRGB: 0xFFFFFF,
        caretRGB: 0xFFFF00,
        selectionRGB: 0xFFFFFF,
        selectionAlpha: 0.35,
        ansi: [
            0x000000, 0xFF5555, 0x55FF55, 0xFFFF55, 0x6699FF, 0xFF55FF, 0x55FFFF, 0xFFFFFF,
            0x808080, 0xFF8080, 0x80FF80, 0xFFFF80, 0x99BBFF, 0xFF80FF, 0x80FFFF, 0xFFFFFF,
        ]
    )

    public static func automatic(dark isDark: Bool) -> MevTerminalTheme {
        isDark ? .dark : .light
    }

    public static func resolve(id: String, dark isDark: Bool) -> MevTerminalTheme {
        switch id {
        case "solarized": .solarized
        case "highContrast": .highContrast
        default: automatic(dark: isDark)
        }
    }

    public var backgroundColor: MevPlatformColor { Self.platformColor(backgroundRGB) }
    public var foregroundColor: MevPlatformColor { Self.platformColor(foregroundRGB) }
    public var caretColor: MevPlatformColor { Self.platformColor(caretRGB) }
    public var selectionColor: MevPlatformColor { Self.platformColor(selectionRGB, alpha: selectionAlpha) }

    public func ansiSwiftUIColor(_ index: Int) -> Color {
        let clamped = ansi[min(max(index, 0), ansi.count - 1)]
        return Color(
            red: Double((clamped >> 16) & 0xFF) / 255,
            green: Double((clamped >> 8) & 0xFF) / 255,
            blue: Double(clamped & 0xFF) / 255
        )
    }

    private static func platformColor(_ rgb: UInt32, alpha: Double = 1.0) -> MevPlatformColor {
        MevPlatformColor(
            red: CGFloat((rgb >> 16) & 0xFF) / 255,
            green: CGFloat((rgb >> 8) & 0xFF) / 255,
            blue: CGFloat(rgb & 0xFF) / 255,
            alpha: CGFloat(alpha)
        )
    }
}

/// Terminal font sizing bounds and monospaced font construction.
public enum MevTerminalFont {
    public static let minSize: CGFloat = 8
    public static let maxSize: CGFloat = 28
    public static let defaultSize: CGFloat = 13

    public static func clamp(_ size: CGFloat) -> CGFloat {
        size.mevClamped(to: minSize...maxSize)
    }

    public static func font(size: CGFloat, family: String = "") -> MevPlatformFont {
        let clamped = clamp(size)
        if !family.isEmpty, let named = MevPlatformFont(name: family, size: clamped) {
            return named
        }
        return MevPlatformFont.monospacedSystemFont(ofSize: clamped, weight: .regular)
    }

    public static func cellSize(for font: MevPlatformFont) -> CGSize {
        let width = ("M" as NSString).size(withAttributes: [.font: font]).width
        #if os(iOS)
        let height = font.lineHeight
        #else
        let height = font.ascender - font.descender + font.leading
        #endif
        return CGSize(width: ceil(width * 100) / 100, height: ceil(height))
    }
}
