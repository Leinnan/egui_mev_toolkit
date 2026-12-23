import Foundation
import OSLog
import Security

/// Generic-password Keychain store supporting single reads, single-IPC batch reads,
/// atomic `addOnly` writes, and macOS data-protection keychain opt-in.
public struct KeychainStore: SecretStore, Sendable {
    public enum Accessibility: Sendable {
        /// Available after first unlock, migrated via encrypted backups.
        case afterFirstUnlock
        /// Available after first unlock, never leaves the device.
        case afterFirstUnlockThisDeviceOnly

        var cfValue: CFString {
            switch self {
            case .afterFirstUnlock: kSecAttrAccessibleAfterFirstUnlock
            case .afterFirstUnlockThisDeviceOnly: kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
            }
        }
    }

    public let service: String
    public let accessibility: Accessibility
    public let useDataProtectionOnMacOS: Bool
    private let logger: Logger

    public init(
        service: String,
        accessibility: Accessibility = .afterFirstUnlockThisDeviceOnly,
        useDataProtectionOnMacOS: Bool = true,
        logSubsystem: String? = nil
    ) {
        self.service = service
        self.accessibility = accessibility
        self.useDataProtectionOnMacOS = useDataProtectionOnMacOS
        self.logger = Logger(subsystem: logSubsystem ?? service, category: "Keychain")
    }

    public func lookup(for account: String) -> SecretLookup {
        var query = baseQuery(account: account)
        query[kSecReturnData as String] = true
        query[kSecMatchLimit as String] = kSecMatchLimitOne

        var result: AnyObject?
        let status = SecItemCopyMatching(query as CFDictionary, &result)
        switch status {
        case errSecSuccess:
            guard let data = result as? Data, let value = String(data: data, encoding: .utf8) else {
                return .unavailable(errSecDecode)
            }
            return .found(value)
        case errSecItemNotFound:
            return .missing
        default:
            logger.error("Keychain read failed: \(status, privacy: .public)")
            return .unavailable(status)
        }
    }

    /// Reads every secret for `service` in one Keychain IPC round-trip and
    /// returns entries matching `accounts` (or all entries if `accounts` is `nil`).
    public func allSecrets(matching accounts: Set<String>? = nil) throws -> [String: String] {
        var query = serviceQuery()
        query[kSecReturnData as String] = true
        query[kSecReturnAttributes as String] = true
        query[kSecMatchLimit as String] = kSecMatchLimitAll

        var result: AnyObject?
        let status = SecItemCopyMatching(query as CFDictionary, &result)
        switch status {
        case errSecSuccess:
            break
        case errSecItemNotFound:
            return [:]
        default:
            logger.error("Keychain batch read failed: \(status, privacy: .public)")
            throw KeychainError(status: status)
        }

        var found: [String: String] = [:]
        for item in result as? [[String: Any]] ?? [] {
            guard let account = item[kSecAttrAccount as String] as? String else { continue }
            if let accounts, !accounts.contains(account) { continue }
            guard let data = item[kSecValueData as String] as? Data,
                  let value = String(data: data, encoding: .utf8) else { continue }
            found[account] = value
        }
        return found
    }

    public func secrets(forAccounts accounts: [String]) throws -> [String: String] {
        guard !accounts.isEmpty else { return [:] }
        return try allSecrets(matching: Set(accounts))
    }

    @discardableResult
    public func setSecret(_ secret: String, for account: String) -> Bool {
        write(secret, for: account, addOnly: false) == errSecSuccess
    }

    /// Inserts `secret` only when no item exists yet for `account`.
    /// Returns the raw `OSStatus` (`errSecDuplicateItem` if already present).
    @discardableResult
    public func write(_ secret: String, for account: String, addOnly: Bool = false) -> OSStatus {
        let data = Data(secret.utf8)
        let attributes: [String: Any] = [
            kSecValueData as String: data,
            kSecAttrAccessible as String: accessibility.cfValue,
        ]
        var status = addOnly
            ? errSecItemNotFound
            : SecItemUpdate(baseQuery(account: account) as CFDictionary, attributes as CFDictionary)
        if status == errSecItemNotFound {
            var addQuery = baseQuery(account: account)
            addQuery.merge(attributes) { _, new in new }
            status = SecItemAdd(addQuery as CFDictionary, nil)
        }
        if status != errSecSuccess && !(addOnly && status == errSecDuplicateItem) {
            logger.error("Keychain write failed: \(status, privacy: .public)")
        }
        return status
    }

    @discardableResult
    public func removeSecret(for account: String) -> Bool {
        let status = SecItemDelete(baseQuery(account: account) as CFDictionary)
        if status != errSecSuccess && status != errSecItemNotFound {
            logger.error("Keychain delete failed: \(status, privacy: .public)")
            return false
        }
        return true
    }

    private func serviceQuery() -> [String: Any] {
        var query: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
        ]
        #if os(macOS)
        if useDataProtectionOnMacOS {
            query[kSecUseDataProtectionKeychain as String] = true
        }
        #endif
        return query
    }

    private func baseQuery(account: String) -> [String: Any] {
        var query = serviceQuery()
        query[kSecAttrAccount as String] = account
        return query
    }
}
