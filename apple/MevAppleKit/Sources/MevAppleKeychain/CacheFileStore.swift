import Foundation

/// File-backed store for large, non-secret cached payloads (e.g. offline snapshots).
/// Payloads at or above `compressionThreshold` bytes are transparently compressed
/// with LZFSE behind a 4-byte magic header.
public struct CacheFileStore: Sendable {
    public let directory: URL
    public let magic: Data
    public let compressionThreshold: Int

    public init(
        directory: URL,
        magic: Data = Data([0x4D, 0x45, 0x56, 0x5A]), // "MEVZ"
        compressionThreshold: Int = 4096
    ) {
        self.directory = directory
        self.magic = magic
        self.compressionThreshold = compressionThreshold
    }

    public func fileURL(for key: String) -> URL {
        let safeName = String(key.unicodeScalars.map {
            CharacterSet.alphanumerics.contains($0) || $0 == "-" ? Character($0) : "_"
        })
        return directory.appendingPathComponent(safeName + ".cache")
    }

    public func load(_ key: String) -> String? {
        guard let raw = try? Data(contentsOf: fileURL(for: key)) else { return nil }
        if raw.count > magic.count, raw.prefix(magic.count) == magic {
            let compressed = raw.dropFirst(magic.count) as NSData
            guard let decompressed = try? compressed.decompressed(using: .lzfse) else { return nil }
            return String(data: decompressed as Data, encoding: .utf8)
        }
        return String(data: raw, encoding: .utf8)
    }

    @discardableResult
    public func save(_ key: String, value: String) -> Bool {
        let url = fileURL(for: key)
        try? FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let raw = Data(value.utf8)
        if raw.count >= compressionThreshold, let compressed = try? (raw as NSData).compressed(using: .lzfse) {
            var out = Data(capacity: magic.count + compressed.length)
            out.append(magic)
            out.append(compressed as Data)
            return (try? out.write(to: url, options: .atomic)) != nil
        }
        return (try? raw.write(to: url, options: .atomic)) != nil
    }

    @discardableResult
    public func delete(_ key: String) -> Bool {
        let url = fileURL(for: key)
        guard FileManager.default.fileExists(atPath: url.path) else { return true }
        return (try? FileManager.default.removeItem(at: url)) != nil
    }
}
