/// Wraps a non-`Sendable` value (such as a generated BoltFFI type) when the
/// caller guarantees exclusive or synchronized access across queues.
public struct UncheckedSendable<T>: @unchecked Sendable {
    public let value: T

    public init(_ value: T) {
        self.value = value
    }
}
