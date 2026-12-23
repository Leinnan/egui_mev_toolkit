import Charts
import Foundation
import SwiftUI

/// Fixed-capacity ring buffer of timestamped metric samples (ignores stale or
/// duplicate timestamps so redundant view refreshes don't add duplicate points).
public struct MevMetricHistory: Equatable, Sendable {
    public struct Sample: Equatable, Identifiable, Sendable {
        public let timestampMs: UInt64
        public let value: Double
        public var id: UInt64 { timestampMs }

        public init(timestampMs: UInt64, value: Double) {
            self.timestampMs = timestampMs
            self.value = value
        }
    }

    public let capacity: Int
    public private(set) var samples: [Sample] = []

    public init(capacity: Int = 60) {
        self.capacity = max(capacity, 1)
    }

    public var latest: Double? { samples.last?.value }

    @discardableResult
    public mutating func append(_ value: Double, timestampMs: UInt64) -> Bool {
        if let last = samples.last, timestampMs <= last.timestampMs {
            return false
        }
        samples.append(Sample(timestampMs: timestampMs, value: value))
        if samples.count > capacity {
            samples.removeFirst(samples.count - capacity)
        }
        return true
    }

    public mutating func removeAll() {
        samples.removeAll()
    }
}

/// Compact area + line sparkline rendered with Swift Charts.
public struct MevSparkline: View {
    public let history: MevMetricHistory
    public var tint: Color
    public var domain: ClosedRange<Double>

    public init(
        history: MevMetricHistory,
        tint: Color = .accentColor,
        domain: ClosedRange<Double> = 0...100
    ) {
        self.history = history
        self.tint = tint
        self.domain = domain
    }

    private struct Point: Identifiable {
        let id: Int
        let value: Double
    }

    private var points: [Point] {
        let offset = history.capacity - history.samples.count
        return history.samples.enumerated().map { Point(id: offset + $0.offset, value: $0.element.value) }
    }

    public var body: some View {
        Chart {
            RuleMark(y: .value("Base", domain.lowerBound))
                .foregroundStyle(tint.opacity(0.2))
                .lineStyle(StrokeStyle(lineWidth: 1, dash: [2, 3]))

            ForEach(points) { point in
                AreaMark(
                    x: .value("Sample", point.id),
                    yStart: .value("Base", domain.lowerBound),
                    yEnd: .value("Value", point.value)
                )
                .foregroundStyle(
                    LinearGradient(
                        colors: [tint.opacity(0.3), tint.opacity(0.02)],
                        startPoint: .top,
                        endPoint: .bottom
                    )
                )
                .interpolationMethod(.monotone)

                LineMark(
                    x: .value("Sample", point.id),
                    y: .value("Value", point.value)
                )
                .foregroundStyle(tint)
                .lineStyle(StrokeStyle(lineWidth: 2, lineCap: .round, lineJoin: .round))
                .interpolationMethod(.monotone)
            }
        }
        .chartXAxis(.hidden)
        .chartYAxis(.hidden)
        .chartXScale(domain: 0...max(1, history.capacity - 1))
        .chartYScale(domain: domain)
    }
}
