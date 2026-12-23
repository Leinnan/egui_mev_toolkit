import SwiftUI

/// Classification of a file's change in a diff summary list.
public enum MevDiffChangeKind: Equatable, Sendable {
    case modified
    case added
    case deleted
    case renamed
    case binary
}

/// Summary row for a changed file: path (or `old → new`), optional change badge,
/// and monospaced `+N` / `−N` line counts.
public struct MevFileChangeRow: View {
    public let path: String
    public let added: Int
    public let removed: Int
    public let oldPath: String?
    public let change: MevDiffChangeKind

    public init(
        path: String,
        added: Int = 0,
        removed: Int = 0,
        oldPath: String? = nil,
        change: MevDiffChangeKind = .modified
    ) {
        self.path = path
        self.added = added
        self.removed = removed
        self.oldPath = oldPath
        self.change = change
    }

    private var changeLabel: String {
        switch change {
        case .added: "Added"
        case .deleted: "Deleted"
        case .renamed: "Renamed"
        case .binary: "Binary"
        case .modified: ""
        }
    }

    private var badgeTint: Color? {
        switch change {
        case .added: .green
        case .deleted: .red
        default: nil
        }
    }

    public var body: some View {
        HStack(spacing: MevSpacing.s) {
            Text(oldPath.map { "\($0) → \(path)" } ?? path)
                .font(.system(.caption, design: .monospaced))
                .lineLimit(1)
                .truncationMode(.middle)
            Spacer(minLength: MevSpacing.s)
            if !changeLabel.isEmpty {
                Text(changeLabel)
                    .foregroundStyle(badgeTint ?? .secondary)
                    .mevBadgeCapsule(tint: badgeTint)
            }
            if added > 0 {
                Text("+\(added)").foregroundStyle(.green)
            }
            if removed > 0 {
                Text("−\(removed)").foregroundStyle(.red)
            }
        }
        .font(.caption.monospacedDigit())
    }
}
