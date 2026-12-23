import SwiftUI

/// Shared layout and interaction modifiers for iOS and macOS views.
public extension View {
    /// Expand small icon controls on iOS to the 44 pt HIG tap target.
    @ViewBuilder
    func mevTapTarget() -> some View {
        #if os(iOS)
        frame(minWidth: MevSize.minTap, minHeight: MevSize.minTap)
            .contentShape(Rectangle())
        #else
        self
        #endif
    }

    /// Center content in a readable column with responsive side inset.
    func mevReadableColumn(maxWidth: CGFloat, compactInset: CGFloat = 20, regularInset: CGFloat = MevSpacing.xl) -> some View {
        modifier(MevReadableColumnModifier(maxWidth: maxWidth, compactInset: compactInset, regularInset: regularInset))
    }

    /// Text-like button style (`.link` on macOS, `.borderless` on iOS).
    @ViewBuilder
    func mevLinkButton() -> some View {
        #if os(macOS)
        buttonStyle(.link)
        #else
        buttonStyle(.borderless)
        #endif
    }

    /// System confirmation dialog for destructive actions.
    func mevDestructiveConfirmation(
        _ title: String,
        message: String? = nil,
        confirmLabel: String,
        isPresented: Binding<Bool>,
        onConfirm: @escaping () -> Void
    ) -> some View {
        confirmationDialog(title, isPresented: isPresented, titleVisibility: .visible) {
            Button(confirmLabel, role: .destructive, action: onConfirm)
            Button("Cancel", role: .cancel) {}
        } message: {
            if let message { Text(message) }
        }
    }

    /// Fixed-width leading icon column so adjacent row titles stay aligned.
    func mevIconColumn(_ width: CGFloat = MevSize.rowIcon) -> some View {
        frame(width: width, alignment: .center)
    }

    /// Compact capsule badge with optional tint color.
    func mevBadgeCapsule(tint: Color? = nil) -> some View {
        font(.caption2.weight(.semibold))
            .padding(.horizontal, 6)
            .padding(.vertical, 1.5)
            .background((tint ?? Color.secondary).opacity(0.15), in: Capsule())
    }
}

private struct MevReadableColumnModifier: ViewModifier {
    let maxWidth: CGFloat
    let compactInset: CGFloat
    let regularInset: CGFloat
    #if os(iOS)
    @Environment(\.horizontalSizeClass) private var sizeClass
    private var inset: CGFloat { sizeClass == .compact ? compactInset : regularInset }
    #else
    private var inset: CGFloat { regularInset }
    #endif

    func body(content: Content) -> some View {
        content
            .padding(.horizontal, inset)
            .frame(maxWidth: maxWidth + 2 * inset, alignment: .leading)
            .frame(maxWidth: .infinity)
    }
}
