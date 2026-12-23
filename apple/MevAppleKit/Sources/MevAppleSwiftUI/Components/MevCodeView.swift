import Foundation
import SwiftUI

/// A semantic syntax-highlighted token span.
public struct MevCodeSpan: Equatable, Sendable {
    public let text: String
    public let kind: String

    public init(text: String, kind: String = "") {
        self.text = text
        self.kind = kind
    }
}

/// Converts semantic code spans into `AttributedString` with optional line
/// truncation and an `NSCache` for smooth scrolling.
public enum MevCodeHighlight {
    private final class Box: @unchecked Sendable {
        let value: AttributedString
        init(_ value: AttributedString) { self.value = value }
    }

    private nonisolated(unsafe) static let cache: NSCache<NSString, Box> = {
        let cache = NSCache<NSString, Box>()
        cache.countLimit = 256
        return cache
    }()

    public static func color(for kind: String) -> Color? {
        switch kind {
        case "keyword": .pink
        case "string": .orange
        case "comment": .secondary
        case "number": .blue
        case "type": .teal
        case "function": .indigo
        case "added": .green
        case "removed": .red
        default: nil
        }
    }

    public static func attributed(
        spans: [MevCodeSpan],
        fallback: String,
        maxLines: Int? = nil
    ) -> AttributedString {
        guard !spans.isEmpty else {
            guard let maxLines else { return AttributedString(fallback) }
            return AttributedString(firstLines(fallback, maxLines: maxLines))
        }
        var out = AttributedString()
        var lines = 0
        for span in spans {
            var piece = span.text
            if let maxLines {
                var kept = Substring()
                for ch in piece {
                    if ch == "\n" {
                        lines += 1
                        if lines >= maxLines { break }
                    }
                    kept.append(ch)
                }
                piece = String(kept)
            }
            var part = AttributedString(piece)
            if let color = color(for: span.kind) { part.foregroundColor = color }
            if span.kind == "comment" { part.inlinePresentationIntent = .emphasized }
            out += part
            if let maxLines, lines >= maxLines { break }
        }
        return out
    }

    public static func cachedAttributed(
        cacheKey: String,
        spans: [MevCodeSpan],
        fallback: String,
        maxLines: Int? = nil
    ) -> AttributedString {
        let key = "\(cacheKey)|\(maxLines ?? -1)" as NSString
        if let hit = cache.object(forKey: key) {
            return hit.value
        }
        let built = attributed(spans: spans, fallback: fallback, maxLines: maxLines)
        cache.setObject(Box(built), forKey: key)
        return built
    }

    public static func lineCount(_ text: String) -> Int {
        var count = 1
        for byte in text.utf8 where byte == 0x0A {
            count += 1
        }
        return count
    }

    public static func clearCache() {
        cache.removeAllObjects()
    }

    private static func firstLines(_ text: String, maxLines: Int) -> String {
        guard maxLines > 0 else { return "" }
        var lines = 0
        for idx in text.indices where text[idx] == "\n" {
            lines += 1
            if lines >= maxLines {
                return String(text[..<idx])
            }
        }
        return text
    }
}
