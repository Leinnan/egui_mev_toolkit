import SwiftUI

/// Fixed-width disclosure chevron that rotates 90° when open.
public struct MevDisclosureChevron: View {
    public let open: Bool

    public init(open: Bool) {
        self.open = open
    }

    public var body: some View {
        Image(systemName: "chevron.right")
            .font(.caption2.bold())
            .rotationEffect(.degrees(open ? 90 : 0))
            .frame(width: MevSize.chevron)
            .foregroundStyle(.tertiary)
            .accessibilityHidden(true)
    }
}

/// Centered large spinner with optional label.
public struct MevLoadingPlaceholder: View {
    public let message: String

    public init(_ message: String = "Loading…") {
        self.message = message
    }

    public var body: some View {
        VStack(spacing: MevSpacing.l) {
            ProgressView().controlSize(.large)
            Text(message).foregroundStyle(.secondary)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .transition(.opacity)
    }
}

/// Inline list row for an in-progress operation.
public struct MevLoadingRow: View {
    public let text: String

    public init(_ text: String) {
        self.text = text
    }

    public var body: some View {
        HStack(spacing: MevSpacing.s) {
            ProgressView()
            Text(text).foregroundStyle(.secondary)
        }
    }
}

/// Inline list row for an error message.
public struct MevErrorRow: View {
    public let text: String

    public init(_ text: String) {
        self.text = text
    }

    public var body: some View {
        Label(text, systemImage: "exclamationmark.triangle.fill")
            .foregroundStyle(.red)
    }
}

/// Settings or list row with aligned leading icon column, title, and optional subtitle.
public struct MevSettingsRow<Icon: View>: View {
    public let title: String
    public let subtitle: String
    @ViewBuilder public let icon: () -> Icon

    public init(title: String, subtitle: String = "", @ViewBuilder icon: @escaping () -> Icon) {
        self.title = title
        self.subtitle = subtitle
        self.icon = icon
    }

    public var body: some View {
        HStack(spacing: MevSpacing.m) {
            icon().mevIconColumn(MevSize.listIcon)
            VStack(alignment: .leading, spacing: MevSpacing.xxs) {
                Text(title)
                if !subtitle.isEmpty {
                    Text(subtitle)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
            }
        }
    }
}

/// Pill-style segmented mode switcher (pairs cleanly with mounted `ZStack` panes).
public struct MevSegmentedBar<Option: Hashable>: View {
    public struct Segment: Identifiable {
        public let value: Option
        public let title: String
        public let disabled: Bool
        public var id: Option { value }

        public init(_ value: Option, title: String, disabled: Bool = false) {
            self.value = value
            self.title = title
            self.disabled = disabled
        }
    }

    public let segments: [Segment]
    @Binding public var selection: Option

    public init(segments: [Segment], selection: Binding<Option>) {
        self.segments = segments
        self._selection = selection
    }

    public var body: some View {
        HStack(spacing: 2) {
            ForEach(segments) { segment in
                let active = selection == segment.value && !segment.disabled
                Button {
                    selection = segment.value
                } label: {
                    Text(segment.title)
                        .font(.subheadline.weight(active ? .semibold : .regular))
                        .foregroundStyle(segment.disabled ? AnyShapeStyle(.tertiary) : (active ? AnyShapeStyle(.primary) : AnyShapeStyle(.secondary)))
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 6)
                        .background {
                            if active {
                                RoundedRectangle(cornerRadius: MevRadius.small - 1, style: .continuous)
                                    .fill(.background)
                            }
                        }
                }
                .buttonStyle(.plain)
                .disabled(segment.disabled)
                .accessibilityAddTraits(active ? .isSelected : [])
            }
        }
        .padding(2)
        .background(Color.mevTertiaryFill, in: RoundedRectangle(cornerRadius: MevRadius.small, style: .continuous))
    }
}
