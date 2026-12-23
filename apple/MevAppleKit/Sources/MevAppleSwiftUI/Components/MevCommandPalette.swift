import SwiftUI

/// A shortcut string such as `"⌘⇧K"` drawn as small key caps.
public struct MevKeyCaps: View {
    public let shortcut: String

    public init(shortcut: String) {
        self.shortcut = shortcut
    }

    public var body: some View {
        HStack(spacing: MevSpacing.xxs) {
            ForEach(Array(shortcut.enumerated()), id: \.offset) { _, key in
                Text(String(key))
                    .font(.caption.weight(.medium))
                    .foregroundStyle(.secondary)
                    .frame(minWidth: MevSize.rowIcon, minHeight: MevSize.rowIcon)
                    .background(Color.mevTertiaryFill, in: RoundedRectangle(cornerRadius: 4, style: .continuous))
            }
        }
        .accessibilityElement()
        .accessibilityLabel(shortcut)
    }
}

/// Item displayed inside `MevCommandPalette`.
public struct MevPaletteItem: Identifiable, Equatable, Sendable {
    public let id: String
    public let title: String
    public let subtitle: String
    public let symbol: String
    public let shortcut: String
    public let monospaced: Bool

    public init(
        id: String,
        title: String,
        subtitle: String = "",
        symbol: String = "bolt",
        shortcut: String = "",
        monospaced: Bool = false
    ) {
        self.id = id
        self.title = title
        self.subtitle = subtitle
        self.symbol = symbol
        self.shortcut = shortcut
        self.monospaced = monospaced
    }
}

/// The default leading icon of a palette row: the item's SF Symbol.
public struct MevPaletteSymbol: View {
    public let name: String

    public init(_ name: String) {
        self.name = name
    }

    public var body: some View {
        Image(systemName: name).foregroundStyle(.secondary)
    }
}

/// Cross-platform quick switcher / command palette with keyboard navigation,
/// optional mode back-chip, loading state, and empty states.
///
/// Pass `icon` to draw a row's leading icon yourself (an avatar, say); it is
/// centred in a `MevSize.listIcon` column. Pass `highlighted` to own the
/// keyboard highlight, an index into `items`: the palette then only reads it
/// and writes it on arrow keys, and keeping it in range is up to the owner.
/// Without it the palette keeps the highlight itself.
public struct MevCommandPalette<Icon: View>: View {
    public let title: String
    public let prompt: String
    public let items: [MevPaletteItem]
    public var modeTitle: String?
    public var searching: Bool
    public var emptyMessage: String?
    @Binding public var query: String
    public let onSelect: (MevPaletteItem) -> Void
    public let onBackOrCancel: () -> Void
    private let highlighted: Binding<Int>?
    private let icon: (MevPaletteItem) -> Icon

    @State private var ownHighlight = 0
    @FocusState private var fieldFocused: Bool

    public init(
        title: String = "Command Palette",
        prompt: String = "Search commands and items",
        items: [MevPaletteItem],
        modeTitle: String? = nil,
        searching: Bool = false,
        emptyMessage: String? = nil,
        query: Binding<String>,
        highlighted: Binding<Int>? = nil,
        onSelect: @escaping (MevPaletteItem) -> Void,
        onBackOrCancel: @escaping () -> Void,
        @ViewBuilder icon: @escaping (MevPaletteItem) -> Icon
    ) {
        self.title = title
        self.prompt = prompt
        self.items = items
        self.modeTitle = modeTitle
        self.searching = searching
        self.emptyMessage = emptyMessage
        self._query = query
        self.onSelect = onSelect
        self.onBackOrCancel = onBackOrCancel
        self.highlighted = highlighted
        self.icon = icon
    }

    private var highlightedIndex: Int { highlighted?.wrappedValue ?? ownHighlight }

    public var body: some View {
        VStack(spacing: 0) {
            searchBar
            Divider()
            ScrollViewReader { proxy in
                List {
                    ForEach(Array(items.enumerated()), id: \.element.id) { index, item in
                        Button {
                            onSelect(item)
                        } label: {
                            row(item)
                        }
                        .buttonStyle(.plain)
                        .listRowBackground(index == highlightedIndex ? Color.accentColor.opacity(0.15) : Color.clear)
                        .id(index)
                    }
                }
                .listStyle(.plain)
                .overlay {
                    if items.isEmpty {
                        if searching {
                            ProgressView()
                        } else if query.isEmpty, let emptyMessage {
                            ContentUnavailableView(emptyMessage, systemImage: "text.magnifyingglass")
                        } else {
                            ContentUnavailableView.search(text: query)
                        }
                    }
                }
                .onChange(of: highlightedIndex) { _, idx in
                    if items.indices.contains(idx) {
                        proxy.scrollTo(idx)
                    }
                }
                .onChange(of: items.count) { _, count in
                    // An owner's highlight is theirs to keep in range.
                    ownHighlight = count == 0 ? 0 : min(ownHighlight, count - 1)
                }
            }
        }
        .onAppear { fieldFocused = true }
    }

    private var searchBar: some View {
        HStack(spacing: MevSpacing.s) {
            if let modeTitle {
                Button(action: onBackOrCancel) {
                    Label(modeTitle, systemImage: "chevron.left")
                        .font(.footnote.weight(.medium))
                        .padding(.horizontal, MevSpacing.m)
                        .frame(minHeight: MevSize.chip)
                        .mevGlassPill()
                }
                .buttonStyle(.plain)
                .keyboardShortcut(.cancelAction)
            } else {
                Image(systemName: "magnifyingglass").foregroundStyle(.secondary)
            }
            TextField(prompt, text: $query)
                .textFieldStyle(.plain)
                .focused($fieldFocused)
                .autocorrectionDisabled()
                #if os(iOS)
                .textInputAutocapitalization(.never)
                .submitLabel(.go)
                #endif
                .onSubmit {
                    if items.indices.contains(highlightedIndex) {
                        onSelect(items[highlightedIndex])
                    }
                }
                .onKeyPress(.upArrow) {
                    move(-1)
                    return .handled
                }
                .onKeyPress(.downArrow) {
                    move(1)
                    return .handled
                }
                .onKeyPress(.escape) {
                    onBackOrCancel()
                    return .handled
                }
            if searching {
                ProgressView().controlSize(.small)
            }
        }
        .frame(minHeight: MevSize.chip)
        .padding(.horizontal, MevSpacing.l)
        .padding(.vertical, MevSpacing.m)
        .background(.bar)
    }

    private func row(_ item: MevPaletteItem) -> some View {
        HStack(spacing: MevSpacing.m) {
            icon(item)
                .mevIconColumn(MevSize.listIcon)
            VStack(alignment: .leading, spacing: MevSpacing.xxs) {
                Text(item.title)
                    .font(item.monospaced ? .system(.callout, design: .monospaced) : .callout)
                    .foregroundStyle(.primary)
                    .lineLimit(1)
                if !item.subtitle.isEmpty {
                    Text(item.subtitle)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .lineLimit(1)
                        .truncationMode(.head)
                }
            }
            Spacer(minLength: MevSpacing.s)
            if !item.shortcut.isEmpty {
                MevKeyCaps(shortcut: item.shortcut)
            }
        }
        .contentShape(Rectangle())
    }

    private func move(_ step: Int) {
        guard !items.isEmpty else { return }
        let next = (highlightedIndex + step + items.count) % items.count
        if let highlighted {
            highlighted.wrappedValue = next
        } else {
            ownHighlight = next
        }
    }
}

public extension MevCommandPalette where Icon == MevPaletteSymbol {
    /// A palette whose rows show their item's SF Symbol.
    init(
        title: String = "Command Palette",
        prompt: String = "Search commands and items",
        items: [MevPaletteItem],
        modeTitle: String? = nil,
        searching: Bool = false,
        emptyMessage: String? = nil,
        query: Binding<String>,
        highlighted: Binding<Int>? = nil,
        onSelect: @escaping (MevPaletteItem) -> Void,
        onBackOrCancel: @escaping () -> Void
    ) {
        self.init(
            title: title,
            prompt: prompt,
            items: items,
            modeTitle: modeTitle,
            searching: searching,
            emptyMessage: emptyMessage,
            query: query,
            highlighted: highlighted,
            onSelect: onSelect,
            onBackOrCancel: onBackOrCancel
        ) { MevPaletteSymbol($0.symbol) }
    }
}
