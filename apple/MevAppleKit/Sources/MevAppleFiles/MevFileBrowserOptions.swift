import Foundation
import SwiftUI

/// High-level filter narrowing a directory listing while keeping folders visible.
public enum MevFileKindFilter: String, CaseIterable, Identifiable, Sendable {
    case all, photos, videos, audio, documents

    public var id: String { rawValue }

    public var title: String {
        switch self {
        case .all: "All"
        case .photos: "Photos"
        case .videos: "Videos"
        case .audio: "Audio"
        case .documents: "Documents"
        }
    }

    public var systemImage: String {
        switch self {
        case .all: "square.grid.2x2"
        case .photos: "photo"
        case .videos: "film"
        case .audio: "music.note"
        case .documents: "doc"
        }
    }

    public static func category(for kind: MevFileKind) -> MevFileKindFilter {
        switch kind {
        case .image: .photos
        case .video: .videos
        case .audio: .audio
        default: .documents
        }
    }

    public func includes(kind: MevFileKind, isDirectory: Bool) -> Bool {
        self == .all || isDirectory || Self.category(for: kind) == self
    }

    /// Returns filter options worth offering for `kinds` (empty when 0 or 1 file kind).
    public static func offered(for entries: [(kind: MevFileKind, isDirectory: Bool)]) -> [MevFileKindFilter] {
        let present = Set(entries.filter { !$0.isDirectory }.map { category(for: $0.kind) })
        guard present.count > 1 else { return [] }
        return [.all] + allCases.filter { present.contains($0) }
    }
}

/// Grid tile size stepped by pinch gestures.
public enum MevGridTileSize: String, CaseIterable, Sendable {
    case small, medium, large

    public var minimumWidth: CGFloat {
        switch self {
        case .small: 76
        case .medium: 100
        case .large: 150
        }
    }

    public var maximumWidth: CGFloat { minimumWidth * 1.6 }

    public func stepped(by magnification: CGFloat) -> MevGridTileSize {
        let sizes = Self.allCases
        guard let index = sizes.firstIndex(of: self) else { return self }
        if magnification > 1.15 { return sizes[min(index + 1, sizes.count - 1)] }
        if magnification < 0.87 { return sizes[max(index - 1, 0)] }
        return self
    }
}
