import Foundation
import Security

/// Tri-state result of reading a secret from a store.
public enum SecretLookup: Equatable, Sendable {
    case found(String)
    case missing
    /// Store could not be read (e.g. Keychain locked before first unlock or OS error).
    case unavailable(OSStatus)
}

/// Storage for small secrets keyed by account name.
public protocol SecretStore: Sendable {
    func lookup(for account: String) -> SecretLookup
    func secret(for account: String) throws -> String?
    func secrets(forAccounts accounts: [String]) throws -> [String: String]
    @discardableResult
    func setSecret(_ secret: String, for account: String) -> Bool
    @discardableResult
    func removeSecret(for account: String) -> Bool
}

public extension SecretStore {
    func secret(for account: String) throws -> String? {
        switch lookup(for: account) {
        case .found(let value): return value
        case .missing: return nil
        case .unavailable(let status): throw KeychainError(status: status)
        }
    }

    func secrets(forAccounts accounts: [String]) throws -> [String: String] {
        var found: [String: String] = [:]
        for account in accounts {
            if let value = try secret(for: account) {
                found[account] = value
            }
        }
        return found
    }
}

/// Error returned when a Keychain operation fails with a non-not-found `OSStatus`.
public struct KeychainError: Error, Equatable, Sendable {
    public let status: OSStatus

    public init(status: OSStatus) {
        self.status = status
    }
}
