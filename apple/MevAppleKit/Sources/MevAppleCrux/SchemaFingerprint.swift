import Foundation

/// Compares the schema fingerprint compiled into the Rust FFI bridge with the
/// constant generated into the Swift `SharedTypes` package.
public enum SchemaFingerprint {
    public static func matches(bridge: String, generated: String) -> Bool {
        let lhs = bridge.trimmingCharacters(in: .whitespacesAndNewlines)
        let rhs = generated.trimmingCharacters(in: .whitespacesAndNewlines)
        return !lhs.isEmpty && lhs == rhs
    }
}
