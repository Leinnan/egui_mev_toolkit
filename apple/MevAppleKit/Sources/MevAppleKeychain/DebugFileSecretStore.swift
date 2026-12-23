import Foundation
import Security

/// Atomic, owner-only (`0600`) JSON secret store for ad-hoc signed macOS Debug
/// builds (avoiding repeated Keychain ACL prompts on every rebuild).
///
/// Corrupt files are never overwritten. Call `migrate(to:removeOnSuccess:)` from
/// release builds to import debug secrets once without replacing existing values.
public final class DebugFileSecretStore: SecretStore, @unchecked Sendable {
    public let fileURL: URL
    private let lock = NSLock()

    public init(fileURL: URL) {
        self.fileURL = fileURL
    }

    public func lookup(for account: String) -> SecretLookup {
        lock.lock()
        defer { lock.unlock() }
        switch readFile() {
        case .success(let all):
            return all[account].map(SecretLookup.found) ?? .missing
        case .failure:
            return .unavailable(errSecDecode)
        }
    }

    public func secrets(forAccounts accounts: [String]) throws -> [String: String] {
        guard !accounts.isEmpty else { return [:] }
        lock.lock()
        defer { lock.unlock() }
        switch readFile() {
        case .success(let all):
            let wanted = Set(accounts)
            return all.filter { wanted.contains($0.key) }
        case .failure:
            throw KeychainError(status: errSecDecode)
        }
    }

    @discardableResult
    public func setSecret(_ secret: String, for account: String) -> Bool {
        lock.lock()
        defer { lock.unlock() }
        return updateFile { $0[account] = secret }
    }

    @discardableResult
    public func removeSecret(for account: String) -> Bool {
        lock.lock()
        defer { lock.unlock() }
        return updateFile { $0[account] = nil }
    }

    /// Import all entries into `keychain` with `addOnly: true` (never overwrites
    /// existing Keychain entries). Removes the file once all entries succeed.
    @discardableResult
    public func migrate(to keychain: KeychainStore, removeOnSuccess: Bool = true) -> Bool {
        lock.lock()
        defer { lock.unlock() }
        guard case .success(let values) = readFile() else { return false }
        guard !values.isEmpty else { return true }
        for (key, value) in values {
            let status = keychain.write(value, for: key, addOnly: true)
            guard status == errSecSuccess || status == errSecDuplicateItem else {
                return false
            }
        }
        if removeOnSuccess {
            try? FileManager.default.removeItem(at: fileURL)
        }
        return true
    }

    private func readFile() -> Result<[String: String], Error> {
        do {
            let data = try Data(contentsOf: fileURL)
            return .success(try JSONDecoder().decode([String: String].self, from: data))
        } catch let error as CocoaError where error.code == .fileReadNoSuchFile || error.code == .fileNoSuchFile {
            return .success([:])
        } catch {
            return .failure(error)
        }
    }

    private func updateFile(_ change: (inout [String: String]) -> Void) -> Bool {
        guard case .success(var values) = readFile() else { return false }
        change(&values)
        return writeFile(values)
    }

    private func writeFile(_ values: [String: String]) -> Bool {
        let dir = fileURL.deletingLastPathComponent()
        do {
            try FileManager.default.createDirectory(
                at: dir,
                withIntermediateDirectories: true,
                attributes: [.posixPermissions: 0o700]
            )
            let data = try JSONEncoder().encode(values)
            let temp = dir.appendingPathComponent(".store-\(UUID().uuidString).json")
            guard FileManager.default.createFile(
                atPath: temp.path,
                contents: data,
                attributes: [.posixPermissions: 0o600]
            ) else {
                return false
            }
            if rename(temp.path, fileURL.path) != 0 {
                try? FileManager.default.removeItem(at: temp)
                return false
            }
            return true
        } catch {
            return false
        }
    }
}
