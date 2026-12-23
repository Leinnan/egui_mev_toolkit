import MevAppleSwiftUI
import SwiftUI

/// Value model describing one row in a generic file/directory tree or list.
public struct MevFileEntry: Identifiable, Equatable, Sendable {
    public let id: String
    public let path: String
    public let name: String
    public let isDirectory: Bool
    public let depth: Int
    public let expanded: Bool
    public let kind: MevFileKind
    public let isDimmed: Bool
    public let subtitle: String?
    public let badge: String?
    public let warning: Bool

    public init(
        id: String? = nil,
        path: String,
        name: String,
        isDirectory: Bool,
        depth: Int = 0,
        expanded: Bool = false,
        kind: MevFileKind? = nil,
        isDimmed: Bool = false,
        subtitle: String? = nil,
        badge: String? = nil,
        warning: Bool = false
    ) {
        self.id = id ?? path
        self.path = path
        self.name = name
        self.isDirectory = isDirectory
        self.depth = depth
        self.expanded = expanded
        self.kind = kind ?? MevFileKind.classify(name: name, isDirectory: isDirectory)
        self.isDimmed = isDimmed
        self.subtitle = subtitle
        self.badge = badge
        self.warning = warning
    }
}

/// Reusable tree row with aligned disclosure chevron, kind icon, depth indent,
/// middle truncation, optional subtitle, and badge.
public struct MevFileTreeRow: View {
    public let entry: MevFileEntry
    public var flat: Bool
    public var indentStep: CGFloat

    public init(
        entry: MevFileEntry,
        flat: Bool = false,
        indentStep: CGFloat = MevSpacing.m
    ) {
        self.entry = entry
        self.flat = flat
        self.indentStep = indentStep
    }

    public var body: some View {
        HStack(spacing: MevSpacing.s) {
            if !flat {
                if entry.isDirectory {
                    MevDisclosureChevron(open: entry.expanded)
                } else {
                    Color.clear.frame(width: MevSize.chevron, height: 1)
                }
            }
            Image(systemName: entry.warning ? "exclamationmark.triangle.fill" : MevFileIcon.symbol(for: entry.kind))
                .foregroundStyle(entry.warning ? .red : MevFileIcon.color(for: entry.kind))
                .mevIconColumn(MevSize.rowIcon)
            VStack(alignment: .leading, spacing: MevSpacing.xxs) {
                Text(flat ? entry.path : entry.name)
                    .foregroundStyle(entry.warning ? .red : (entry.isDimmed ? .secondary : .primary))
                    .lineLimit(1)
                    .truncationMode(.middle)
                if let subtitle = entry.subtitle, !subtitle.isEmpty {
                    Text(subtitle)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .lineLimit(1)
                }
            }
            Spacer(minLength: 0)
            if let badge = entry.badge, !badge.isEmpty {
                Text(badge)
                    .foregroundStyle(.secondary)
                    .mevBadgeCapsule()
            }
        }
        .padding(.leading, flat ? 0 : CGFloat(entry.depth) * indentStep)
        .contentShape(Rectangle())
    }
}

/// Breadcrumb segment for `MevPathBar`.
public struct MevBreadcrumb: Identifiable, Equatable, Sendable {
    public let id: String
    public let name: String
    public let path: String
    public let accessible: Bool

    public init(name: String, path: String, accessible: Bool = true) {
        self.id = path
        self.name = name
        self.path = path
        self.accessible = accessible
    }
}

/// Horizontal scrollable path breadcrumb bar with optional read-only badge and status text.
public struct MevPathBar: View {
    public let breadcrumbs: [MevBreadcrumb]
    public var readOnly: Bool
    public var statusText: String
    public var onSelect: (MevBreadcrumb) -> Void

    public init(
        breadcrumbs: [MevBreadcrumb],
        readOnly: Bool = false,
        statusText: String = "",
        onSelect: @escaping (MevBreadcrumb) -> Void
    ) {
        self.breadcrumbs = breadcrumbs
        self.readOnly = readOnly
        self.statusText = statusText
        self.onSelect = onSelect
    }

    public var body: some View {
        HStack(spacing: MevSpacing.xs) {
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 2) {
                    ForEach(Array(breadcrumbs.enumerated()), id: \.element.id) { index, crumb in
                        if index > 0 {
                            Image(systemName: "chevron.right")
                                .font(.caption2)
                                .foregroundStyle(.tertiary)
                        }
                        Button {
                            onSelect(crumb)
                        } label: {
                            Label(crumb.name, systemImage: index == 0 ? "externaldrive" : "folder")
                                .labelStyle(.titleAndIcon)
                                .lineLimit(1)
                        }
                        .buttonStyle(.borderless)
                        .disabled(!crumb.accessible)
                        .foregroundStyle(index == breadcrumbs.count - 1 ? .primary : .secondary)
                    }
                }
            }
            if readOnly {
                Text("Read only")
                    .font(.caption2.weight(.semibold))
                    .padding(.horizontal, 6)
                    .padding(.vertical, 2)
                    .background(Color.mevTertiaryFill, in: Capsule())
            }
            if !statusText.isEmpty {
                Text(statusText)
                    .foregroundStyle(.secondary)
                    .monospacedDigit()
                    .lineLimit(1)
                    .layoutPriority(1)
            }
        }
        .font(.caption)
        .padding(.horizontal, MevSpacing.s)
        .frame(height: 26)
        .background(.bar)
    }
}

/// Shared empty/loading state overlay for file browsers and trees.
public struct MevBrowserEmptyState: View {
    public let loading: Bool
    public let query: String
    public var emptyTitle: String
    public var emptyMessage: String
    public var loadingMessage: String

    public init(
        loading: Bool,
        query: String = "",
        emptyTitle: String = "No Files",
        emptyMessage: String = "This folder is empty.",
        loadingMessage: String = "Loading…"
    ) {
        self.loading = loading
        self.query = query
        self.emptyTitle = emptyTitle
        self.emptyMessage = emptyMessage
        self.loadingMessage = loadingMessage
    }

    public var body: some View {
        if loading {
            MevLoadingPlaceholder(loadingMessage)
        } else if !query.isEmpty {
            ContentUnavailableView.search(text: query)
        } else {
            ContentUnavailableView(emptyTitle, systemImage: "folder", description: Text(emptyMessage))
        }
    }
}
