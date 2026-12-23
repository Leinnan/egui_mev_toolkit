// Canonical zero-copy BincodeSerializer override managed by mev_crux_codegen.

import Foundation

public class BincodeSerializer: BinarySerializer {
    public let MAX_LENGTH: Int = 1 << 31 - 1

    public init() {
        super.init(maxContainerDepth: Int.max)
    }

    override public func serialize_len(value: Int) throws {
        guard value >= 0, value <= MAX_LENGTH else {
            throw SerializationError.invalidValue(issue: "Invalid length value")
        }
        try serialize_u64(value: UInt64(value))
    }

    override public func serialize_f32(value: Float) throws {
        try serialize_u32(value: value.bitPattern)
    }

    override public func serialize_f64(value: Double) throws {
        try serialize_u64(value: value.bitPattern)
    }

    override public func serialize_variant_index(value: UInt32) throws {
        try serialize_u32(value: value)
    }

    override public func sort_map_entries(offsets: [Int]) {
        // Not required by the format.
    }
}
