import Foundation
import XCTest
@testable import MevAppleCrux
@testable import MevAppleFiles
@testable import MevAppleKeychain
@testable import MevApplePerf
@testable import MevApplePlatform
@testable import MevAppleQR
@testable import MevAppleSwiftUI
@testable import MevAppleTerminal

final class MevAppleKitTests: XCTestCase {
    func testDebugFileSecretStorePermissionsAndCorruptPreservation() throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("mev-secret-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: dir) }
        let file = dir.appendingPathComponent("store.json")
        let store = DebugFileSecretStore(fileURL: file)

        XCTAssertEqual(store.lookup(for: "token"), .missing)
        XCTAssertTrue(store.setSecret("abc123", for: "token"))
        XCTAssertEqual(store.lookup(for: "token"), .found("abc123"))

        let attrs = try FileManager.default.attributesOfItem(atPath: file.path)
        let perms = (attrs[.posixPermissions] as? NSNumber)?.intValue
        XCTAssertEqual(perms, 0o600)

        XCTAssertEqual(try store.secrets(forAccounts: ["token", "missing"]), ["token": "abc123"])
        XCTAssertTrue(store.removeSecret(for: "token"))
        XCTAssertEqual(store.lookup(for: "token"), .missing)

        try Data("not json".utf8).write(to: file)
        XCTAssertEqual(store.lookup(for: "token"), .unavailable(errSecDecode))
        XCTAssertFalse(store.setSecret("overwrite", for: "token"))
        XCTAssertEqual(try String(contentsOf: file, encoding: .utf8), "not json")
    }

    func testCacheFileStoreRawAndLZFSE() {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("mev-cache-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: dir) }
        let store = CacheFileStore(directory: dir)

        XCTAssertTrue(store.save("cache:small", value: "hello"))
        XCTAssertEqual(store.load("cache:small"), "hello")

        let large = String(repeating: "abcdef0123456789", count: 600) // > 4 KB
        XCTAssertTrue(store.save("cache:large", value: large))
        XCTAssertEqual(store.load("cache:large"), large)

        let rawOnDisk = try? Data(contentsOf: store.fileURL(for: "cache:large"))
        XCTAssertEqual(rawOnDisk?.prefix(4), store.magic)

        XCTAssertTrue(store.delete("cache:large"))
        XCTAssertNil(store.load("cache:large"))
    }

    func testQRCodeRoundTrip() {
        let payload = "mev-toolkit-qr-test-12345"
        guard let png = QRCode.pngData(for: payload) else {
            return XCTFail("expected PNG data")
        }
        XCTAssertEqual(QRCode.decode(imageData: png), payload)
    }

    func testSchemaFingerprintMatchesTrimmed() {
        XCTAssertTrue(SchemaFingerprint.matches(bridge: "0123456789abcdef\n", generated: "0123456789abcdef"))
        XCTAssertFalse(SchemaFingerprint.matches(bridge: "", generated: ""))
        XCTAssertFalse(SchemaFingerprint.matches(bridge: "aaaa", generated: "bbbb"))
    }

    @MainActor
    func testRefreshCoalescerCoalescesBurst() async {
        var count = 0
        let coalescer = RefreshCoalescer(window: .milliseconds(20)) {
            count += 1
        }
        coalescer.schedule()
        coalescer.schedule()
        coalescer.schedule()
        try? await Task.sleep(for: .milliseconds(80))
        XCTAssertEqual(count, 1)
    }

    func testPerfSignpostFormatting() {
        XCTAssertEqual(PerfSignpost.ms(1_000_000, 17_500_000), "16.5")
        let perf = PerfSignpost(subsystem: "dev.mev.test", category: "Unit")
        XCTAssertEqual(perf.interval("work") { 42 }, 42)
    }

    func testFormattersAndClamping() {
        XCTAssertEqual(MevFormatters.fileName(fromPath: "/a/b/file.txt"), "file.txt")
        XCTAssertEqual(MevFormatters.fileName(fromPath: #"C:\Users\me\doc.md"#), "doc.md")
        XCTAssertEqual(MevFormatters.uptime(90_060), "1d 1h 1m")
        XCTAssertEqual(MevFormatters.uptime(3_660), "1h 1m")
        XCTAssertEqual(MevFormatters.uptime(120), "2m")
        XCTAssertEqual(MevFormatters.bytes(0), "")
        XCTAssertFalse(MevFormatters.bytes(1024).isEmpty)
        XCTAssertEqual(15.mevClamped(to: 0...10), 10)
        XCTAssertEqual((-3).mevClamped(to: 0...10), 0)
    }

    func testFileKindClassificationAndFilters() {
        XCTAssertEqual(MevFileKind.classify(name: "dir", isDirectory: true), .folder)
        XCTAssertEqual(MevFileKind.classify(name: "main.rs"), .code)
        XCTAssertEqual(MevFileKind.classify(name: "photo.HEIC"), .image)
        XCTAssertEqual(MevFileKind.classify(name: "report.pdf"), .pdf)
        XCTAssertEqual(MevFileKind.classify(name: "archive.tar.gz"), .archive)
        XCTAssertEqual(MevFileKind.classify(name: "Justfile"), .build)
        XCTAssertEqual(MevFileKind.classify(name: "blob", mimeType: "audio/mpeg"), .audio)

        let singleKind: [(kind: MevFileKind, isDirectory: Bool)] = [(.image, false), (.folder, true)]
        XCTAssertTrue(MevFileKindFilter.offered(for: singleKind).isEmpty)

        let multiKind: [(kind: MevFileKind, isDirectory: Bool)] = [(.image, false), (.video, false), (.folder, true)]
        XCTAssertEqual(MevFileKindFilter.offered(for: multiKind), [.all, .photos, .videos])
        XCTAssertTrue(MevFileKindFilter.photos.includes(kind: .folder, isDirectory: true))
        XCTAssertFalse(MevFileKindFilter.photos.includes(kind: .video, isDirectory: false))

        XCTAssertEqual(MevGridTileSize.medium.stepped(by: 1.3), .large)
        XCTAssertEqual(MevGridTileSize.medium.stepped(by: 0.7), .small)
        XCTAssertEqual(MevGridTileSize.medium.stepped(by: 1.0), .medium)
    }

    func testMetricHistoryDeduplicatesAndCaps() {
        var history = MevMetricHistory(capacity: 2)
        XCTAssertTrue(history.append(10, timestampMs: 100))
        XCTAssertFalse(history.append(20, timestampMs: 100))
        XCTAssertFalse(history.append(30, timestampMs: 90))
        XCTAssertTrue(history.append(40, timestampMs: 200))
        XCTAssertTrue(history.append(50, timestampMs: 300))
        XCTAssertEqual(history.samples.count, 2)
        XCTAssertEqual(history.latest, 50)
    }

    func testTerminalPaletteAndGridPlainText() {
        XCTAssertNil(MevTerminalPalette.color(for: -1))
        XCTAssertNotNil(MevTerminalPalette.color(for: 1))
        XCTAssertNotNil(MevTerminalPalette.color(for: 200))
        XCTAssertNotNil(MevTerminalPalette.color(for: 250))
        XCTAssertNotNil(MevTerminalPalette.color(for: 0x112_3456))
        XCTAssertEqual(MevTerminalTheme.resolve(id: "solarized", dark: false), .solarized)
        XCTAssertEqual(MevTerminalTheme.resolve(id: "unknown", dark: true), .dark)
        XCTAssertEqual(MevTerminalFont.clamp(100), MevTerminalFont.maxSize)

        let grid = MevTerminalGridModel(
            id: "s1",
            lines: [
                MevTerminalLine(spans: [MevTerminalSpan(text: "hello   ")]),
                MevTerminalLine(spans: [MevTerminalSpan(text: "   ")]),
            ],
            rows: 2,
            cols: 8
        )
        XCTAssertEqual(grid.plainText, "hello")
    }

    func testCodeHighlightLineCountAndTruncation() {
        let sample = "a\nb\nc\nd"
        XCTAssertEqual(MevCodeHighlight.lineCount(sample), 4)
        let truncated = MevCodeHighlight.attributed(spans: [], fallback: sample, maxLines: 2)
        XCTAssertEqual(String(truncated.characters), "a\nb")
    }

    @MainActor
    func testToastStoreCapsQueue() {
        let store = MevToastStore(maxVisible: 2)
        store.info("one")
        store.success("two")
        store.warning("three")
        XCTAssertEqual(store.toasts.count, 2)
        XCTAssertEqual(store.toasts.first?.message, "two")
        XCTAssertEqual(store.queuedCount, 1)
        store.dismissAll()
        XCTAssertTrue(store.toasts.isEmpty)
    }
}
