import Foundation
#if canImport(UIKit)
import UIKit
public typealias MevPlatformColor = UIColor
public typealias MevPlatformFont = UIFont
public typealias MevPlatformImage = UIImage
#else
import AppKit
public typealias MevPlatformColor = NSColor
public typealias MevPlatformFont = NSFont
public typealias MevPlatformImage = NSImage
#endif

/// Cross-platform clipboard helpers for iOS and macOS.
public enum MevPasteboard {
    public static func copy(_ text: String) {
        #if canImport(UIKit)
        UIPasteboard.general.string = text
        #else
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(text, forType: .string)
        #endif
    }

    public static func string() -> String? {
        #if canImport(UIKit)
        UIPasteboard.general.string
        #else
        NSPasteboard.general.string(forType: .string)
        #endif
    }

    public static var hasStrings: Bool {
        #if canImport(UIKit)
        UIPasteboard.general.hasStrings
        #else
        NSPasteboard.general.string(forType: .string) != nil
        #endif
    }
}

/// Cross-platform system utilities: standard folders, device name, URL opening/reveal.
public enum MevPlatformSystem {
    /// App-private state folder (`Application Support/<appName>` on macOS,
    /// `Application Support` or `Application Support/<appName>` on iOS).
    public static func applicationSupportDirectory(appName: String? = nil) -> URL {
        let base = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        if let appName, !appName.isEmpty {
            return base.appendingPathComponent(appName, isDirectory: true)
        }
        return base
    }

    /// User-visible documents folder.
    public static var documentsDirectory: URL {
        FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
    }

    /// Cache folder, optionally scoped to `appName`.
    public static func cachesDirectory(appName: String? = nil) -> URL? {
        guard let base = FileManager.default.urls(for: .cachesDirectory, in: .userDomainMask).first else {
            return nil
        }
        if let appName, !appName.isEmpty {
            return base.appendingPathComponent(appName, isDirectory: true)
        }
        return base
    }

    @MainActor
    public static var deviceName: String {
        #if canImport(UIKit)
        UIDevice.current.name
        #else
        Host.current().localizedName ?? "Mac"
        #endif
    }

    @MainActor
    public static var isPhone: Bool {
        #if os(iOS)
        UIDevice.current.userInterfaceIdiom == .phone
        #else
        false
        #endif
    }

    @MainActor
    public static func open(_ url: URL) {
        #if canImport(UIKit)
        UIApplication.shared.open(url)
        #else
        NSWorkspace.shared.open(url)
        #endif
    }

    @MainActor
    public static func reveal(_ url: URL) {
        #if os(macOS)
        NSWorkspace.shared.activateFileViewerSelecting([url])
        #else
        UIApplication.shared.open(url)
        #endif
    }
}
