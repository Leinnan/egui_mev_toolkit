import Foundation

/// Centralized formatting helpers for paths, byte sizes, uptimes, and dates.
public enum MevFormatters {
    private nonisolated(unsafe) static let relativeFormatter: RelativeDateTimeFormatter = {
        let formatter = RelativeDateTimeFormatter()
        formatter.unitsStyle = .abbreviated
        return formatter
    }()

    /// Last component of a POSIX or Windows path.
    public static func fileName(fromPath path: String) -> String {
        path.split(whereSeparator: { $0 == "/" || $0 == "\\" }).last.map(String.init) ?? path
    }

    /// Human-readable file size (`""` for zero bytes).
    public static func bytes(_ count: UInt64, style: ByteCountFormatter.CountStyle = .file) -> String {
        guard count > 0 else { return "" }
        return ByteCountFormatter.string(fromByteCount: Int64(clamping: count), countStyle: style)
    }

    /// Human-readable memory size (e.g. `"1.2 GB"`).
    public static func memoryBytes(_ count: UInt64) -> String {
        ByteCountFormatter.string(fromByteCount: Int64(clamping: count), countStyle: .memory)
    }

    /// Human-readable uptime duration (e.g. `"2d 5h 30m"`).
    public static func uptime(_ seconds: UInt64) -> String {
        let days = seconds / 86_400
        let hours = (seconds % 86_400) / 3_600
        let minutes = (seconds % 3_600) / 60
        if days > 0 { return "\(days)d \(hours)h \(minutes)m" }
        if hours > 0 { return "\(hours)h \(minutes)m" }
        return "\(minutes)m"
    }

    /// Formats a Unix epoch timestamp (seconds) like iOS Files:
    /// relative within 7 days, `"Mar 5"` in the same year, `"Mar 5, 2024"` otherwise.
    public static func fileDate(_ epoch: UInt64, relativeTo now: Date = Date(), calendar: Calendar = .current) -> String {
        guard epoch > 0 else { return "" }
        let date = Date(timeIntervalSince1970: TimeInterval(epoch))
        if let daysDiff = calendar.dateComponents([.day], from: date, to: now).day,
           daysDiff >= 0, daysDiff < 7 {
            return relativeFormatter.localizedString(for: date, relativeTo: now)
        }
        if calendar.component(.year, from: date) == calendar.component(.year, from: now) {
            return date.formatted(.dateTime.month(.abbreviated).day())
        }
        return date.formatted(.dateTime.month(.abbreviated).day().year())
    }

    /// Relative date using abbreviated units, returning `"Just now"` within the last minute.
    public static func relativeDate(_ date: Date, relativeTo now: Date = Date()) -> String {
        if now.timeIntervalSince(date) < 60 {
            return "Just now"
        }
        return relativeFormatter.localizedString(for: date, relativeTo: now)
    }

    /// Age string from a Unix millisecond timestamp (e.g. `"15s ago"` or `"just now"`).
    public static func relativeAge(fromUnixMs value: UInt64, relativeTo now: Date = Date()) -> String {
        let seconds = Int(now.timeIntervalSince1970) - Int(value / 1000)
        if seconds <= 0 {
            return "just now"
        }
        return "\(seconds)s ago"
    }
}
