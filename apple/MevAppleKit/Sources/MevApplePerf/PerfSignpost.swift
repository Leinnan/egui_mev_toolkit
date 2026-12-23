import Foundation
import os

/// Lightweight signpost + monotonic timing helper for Instruments and slow-frame logging.
public struct PerfSignpost: Sendable {
    public let signposter: OSSignposter
    public let logger: Logger

    public init(subsystem: String, category: String = "Perf") {
        self.signposter = OSSignposter(subsystem: subsystem, category: category)
        self.logger = Logger(subsystem: subsystem, category: category)
    }

    /// Monotonic timestamp in nanoseconds.
    public static func now() -> UInt64 {
        DispatchTime.now().uptimeNanoseconds
    }

    /// Formatted elapsed milliseconds between two `now()` values.
    public static func ms(_ from: UInt64, _ to: UInt64) -> String {
        String(format: "%.1f", Double(to &- from) / 1_000_000)
    }

    /// Run `body` inside a named signpost interval.
    public func interval<T>(_ name: StaticString, _ body: () throws -> T) rethrows -> T {
        let state = signposter.beginInterval(name)
        defer { signposter.endInterval(name, state) }
        return try body()
    }

    /// Emit a single signpost event.
    public func event(_ name: StaticString) {
        signposter.emitEvent(name)
    }

    /// Log when an operation took longer than `thresholdMs` (default 16 ms frame budget).
    /// Returns `true` when logged.
    @discardableResult
    public func logSlow(
        _ what: String,
        since start: UInt64,
        thresholdMs: Double = 16,
        detail: String = ""
    ) -> Bool {
        let end = Self.now()
        let elapsedNs = end &- start
        guard Double(elapsedNs) > thresholdMs * 1_000_000 else { return false }
        #if DEBUG
        logger.notice("slow \(what, privacy: .public): \(Self.ms(start, end), privacy: .public) ms \(detail, privacy: .public)")
        #endif
        return true
    }
}
