import MevApplePlatform
import MevAppleSwiftUI
import SwiftUI
import UniformTypeIdentifiers

/// Value model for a file's Get Info inspector.
public struct MevFileMetadata: Equatable, Sendable {
    public let name: String
    public let path: String
    public let isDirectory: Bool
    public let isSymlink: Bool
    public let symlinkTarget: String?
    public let kind: MevFileKind
    public let size: UInt64
    public let modifiedEpoch: UInt64
    public let createdEpoch: UInt64?
    public let accessedEpoch: UInt64?
    public let readOnly: Bool
    public let owner: String?
    public let unixMode: String?
    public let mimeType: String?

    public init(
        name: String,
        path: String,
        isDirectory: Bool,
        isSymlink: Bool = false,
        symlinkTarget: String? = nil,
        kind: MevFileKind? = nil,
        size: UInt64 = 0,
        modifiedEpoch: UInt64 = 0,
        createdEpoch: UInt64? = nil,
        accessedEpoch: UInt64? = nil,
        readOnly: Bool = false,
        owner: String? = nil,
        unixMode: String? = nil,
        mimeType: String? = nil
    ) {
        self.name = name
        self.path = path
        self.isDirectory = isDirectory
        self.isSymlink = isSymlink
        self.symlinkTarget = symlinkTarget
        self.kind = kind ?? MevFileKind.classify(name: name, mimeType: mimeType, isDirectory: isDirectory)
        self.size = size
        self.modifiedEpoch = modifiedEpoch
        self.createdEpoch = createdEpoch
        self.accessedEpoch = accessedEpoch
        self.readOnly = readOnly
        self.owner = owner
        self.unixMode = unixMode
        self.mimeType = mimeType
    }
}

/// Cross-platform Get Info inspector form for files and folders.
public struct MevFileInfoView: View {
    public let metadata: MevFileMetadata?
    public let loading: Bool
    public let thumbnail: MevPlatformImage?

    public init(metadata: MevFileMetadata?, loading: Bool = false, thumbnail: MevPlatformImage? = nil) {
        self.metadata = metadata
        self.loading = loading
        self.thumbnail = thumbnail
    }

    public var body: some View {
        if let meta = metadata {
            Form {
                Section {
                    HStack(spacing: MevSpacing.s) {
                        headerIcon(for: meta)
                        VStack(alignment: .leading, spacing: 2) {
                            Text(meta.name)
                                .font(.headline)
                                .lineLimit(2)
                                .textSelection(.enabled)
                            Text(meta.isDirectory ? "Folder" : MevFormatters.bytes(meta.size))
                                .font(.caption)
                                .foregroundStyle(.secondary)
                        }
                    }
                }

                Section("General") {
                    LabeledContent("Kind", value: kindDescription(for: meta))
                    LabeledContent("Where") {
                        Text(meta.path)
                            .textSelection(.enabled)
                            .multilineTextAlignment(.trailing)
                    }
                    if meta.isSymlink {
                        LabeledContent("Link to", value: meta.symlinkTarget ?? "Unknown")
                    }
                }

                Section("Dates") {
                    LabeledContent("Modified", value: formatEpoch(meta.modifiedEpoch))
                    if let created = meta.createdEpoch {
                        LabeledContent("Created", value: formatEpoch(created))
                    }
                    if let accessed = meta.accessedEpoch {
                        LabeledContent("Last opened", value: formatEpoch(accessed))
                    }
                }

                Section("Permissions") {
                    LabeledContent("Access", value: meta.readOnly ? "Read only" : "Read & write")
                    if let owner = meta.owner {
                        LabeledContent("Owner", value: owner)
                    }
                    if let mode = meta.unixMode {
                        LabeledContent("Mode", value: mode).monospaced()
                    }
                }

                Button("Copy Path", systemImage: "doc.on.doc") {
                    MevPasteboard.copy(meta.path)
                }
            }
            .formStyle(.grouped)
        } else if loading {
            MevLoadingPlaceholder("Loading info…")
        } else {
            ContentUnavailableView(
                "No Selection",
                systemImage: "info.circle",
                description: Text("Select a file or folder to see its details.")
            )
        }
    }

    @ViewBuilder
    private func headerIcon(for meta: MevFileMetadata) -> some View {
        if let thumbnail {
            #if canImport(UIKit)
            Image(uiImage: thumbnail)
                .resizable()
                .aspectRatio(contentMode: .fill)
                .frame(width: 48, height: 48)
                .clipShape(RoundedRectangle(cornerRadius: MevRadius.small, style: .continuous))
            #else
            Image(nsImage: thumbnail)
                .resizable()
                .aspectRatio(contentMode: .fill)
                .frame(width: 48, height: 48)
                .clipShape(RoundedRectangle(cornerRadius: MevRadius.small, style: .continuous))
            #endif
        } else {
            Image(systemName: MevFileIcon.symbol(for: meta.kind))
                .font(.largeTitle)
                .foregroundStyle(MevFileIcon.color(for: meta.kind))
                .frame(width: 48, height: 48)
        }
    }

    private func kindDescription(for meta: MevFileMetadata) -> String {
        if meta.isDirectory { return "Folder" }
        if meta.isSymlink { return "Alias" }
        let ext = (meta.name as NSString).pathExtension
        return UTType(filenameExtension: ext)?.localizedDescription ?? meta.mimeType ?? "Document"
    }

    private func formatEpoch(_ epoch: UInt64) -> String {
        guard epoch > 0 else { return "Unknown" }
        return Date(timeIntervalSince1970: TimeInterval(epoch))
            .formatted(date: .abbreviated, time: .shortened)
    }
}
