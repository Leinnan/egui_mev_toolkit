import CoreGraphics
import Foundation

public extension Comparable {
    /// Clamp `self` to `range`.
    func mevClamped(to range: ClosedRange<Self>) -> Self {
        min(max(self, range.lowerBound), range.upperBound)
    }
}
