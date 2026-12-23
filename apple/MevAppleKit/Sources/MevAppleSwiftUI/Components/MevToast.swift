import Observation
import SwiftUI

/// A transient toast notification with optional action (e.g. Undo).
public struct MevToast: Identifiable, Sendable {
    public enum Style: Sendable {
        case info, success, warning, error

        public var color: Color {
            switch self {
            case .info: .accentColor
            case .success: .green
            case .warning: .orange
            case .error: .red
            }
        }

        public var defaultIcon: String {
            switch self {
            case .info: "info.circle.fill"
            case .success: "checkmark.circle.fill"
            case .warning: "exclamationmark.triangle.fill"
            case .error: "exclamationmark.octagon.fill"
            }
        }
    }

    public let id: UUID
    public let message: String
    public let style: Style
    public let icon: String
    public let actionLabel: String?
    public let action: (@MainActor @Sendable () -> Void)?

    public init(
        id: UUID = UUID(),
        message: String,
        style: Style = .info,
        icon: String? = nil,
        actionLabel: String? = nil,
        action: (@MainActor @Sendable () -> Void)? = nil
    ) {
        self.id = id
        self.message = message
        self.style = style
        self.icon = icon ?? style.defaultIcon
        self.actionLabel = actionLabel
        self.action = action
    }

    /// Auto-dismiss duration scaled for readability and optional action button.
    public var duration: Duration {
        let base: Double = if actionLabel != nil {
            7.0
        } else {
            switch style {
            case .info, .success: 3.5
            case .warning, .error: 7.0
            }
        }
        return .seconds(base + Double(message.count) / 40.0)
    }
}

/// Observable toast queue supporting both stacked overlays and single-capsule mode.
@MainActor
@Observable
public final class MevToastStore {
    public private(set) var toasts: [MevToast] = []
    public let maxVisible: Int

    public init(maxVisible: Int = 4) {
        self.maxVisible = max(1, maxVisible)
    }

    public var current: MevToast? { toasts.first }
    public var queuedCount: Int { max(0, toasts.count - 1) }

    public func show(_ toast: MevToast) {
        toasts.append(toast)
        if toasts.count > maxVisible {
            toasts.removeFirst(toasts.count - maxVisible)
        }
    }

    public func info(_ message: String, icon: String? = nil, actionLabel: String? = nil, action: (@MainActor @Sendable () -> Void)? = nil) {
        show(MevToast(message: message, style: .info, icon: icon, actionLabel: actionLabel, action: action))
    }

    public func success(_ message: String, icon: String? = nil, actionLabel: String? = nil, action: (@MainActor @Sendable () -> Void)? = nil) {
        show(MevToast(message: message, style: .success, icon: icon, actionLabel: actionLabel, action: action))
    }

    public func warning(_ message: String, icon: String? = nil) {
        show(MevToast(message: message, style: .warning, icon: icon))
    }

    public func error(_ message: String, icon: String? = nil) {
        show(MevToast(message: message, style: .error, icon: icon))
    }

    public func dismiss(_ id: UUID) {
        MevAnimation.withConditional(MevAnimation.standard) {
            toasts.removeAll { $0.id == id }
        }
    }

    public func dismissAll() {
        MevAnimation.withConditional(MevAnimation.standard) {
            toasts.removeAll()
        }
    }
}

/// Accessible capsule toast with optional Undo/action button, `+N` queue count,
/// macOS hover pause & close button, iOS swipe-to-dismiss, and VoiceOver handling.
public struct MevToastCapsule: View {
    public let toast: MevToast
    public var queuedCount: Int = 0
    public var edge: Edge = .top
    public var onDismiss: () -> Void

    @State private var dragOffset: CGFloat = 0
    @State private var hovering = false
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(\.accessibilityVoiceOverEnabled) private var voiceOver

    public init(
        toast: MevToast,
        queuedCount: Int = 0,
        edge: Edge = .top,
        onDismiss: @escaping () -> Void
    ) {
        self.toast = toast
        self.queuedCount = queuedCount
        self.edge = edge
        self.onDismiss = onDismiss
    }

    public var body: some View {
        HStack(spacing: MevSpacing.s) {
            Image(systemName: toast.icon)
                .foregroundStyle(toast.style.color)
                .mevIconColumn(MevSize.rowIcon)
            Text(toast.message)
                .font(.footnote)
                .lineLimit(4)
                .fixedSize(horizontal: false, vertical: true)
            Spacer(minLength: 0)
            if let label = toast.actionLabel, let action = toast.action {
                Button(label) {
                    action()
                    onDismiss()
                }
                .font(.footnote.weight(.semibold))
                .buttonStyle(.borderless)
                .foregroundStyle(Color.accentColor)
            }
            if queuedCount > 0 {
                Text("+\(queuedCount)")
                    .monospacedDigit()
                    .mevBadgeCapsule()
                    .accessibilityLabel("\(queuedCount) more")
            }
            #if os(macOS)
            Button(action: onDismiss) {
                Image(systemName: "xmark")
                    .font(.caption.weight(.semibold))
            }
            .buttonStyle(.plain)
            .foregroundStyle(.secondary)
            .help("Dismiss")
            .accessibilityLabel("Dismiss")
            #endif
        }
        .padding(.horizontal, MevSpacing.l)
        .padding(.vertical, MevSpacing.m)
        .mevGlassPill(interactive: false)
        #if os(macOS)
        .frame(maxWidth: 520)
        .onHover { hovering = $0 }
        #else
        .padding(.horizontal, MevSpacing.s)
        .offset(y: edge == .top ? min(0, dragOffset) : max(0, dragOffset))
        .gesture(
            DragGesture(minimumDistance: 8)
                .onChanged { dragOffset = $0.translation.height }
                .onEnded { value in
                    let shouldDismiss = edge == .top ? value.translation.height < -24 : value.translation.height > 24
                    if shouldDismiss { onDismiss() }
                    withAnimation(MevAnimation.snappy) { dragOffset = 0 }
                }
        )
        .onTapGesture(perform: onDismiss)
        #endif
        .accessibilityElement(children: .combine)
        .accessibilityAction(named: "Dismiss", onDismiss)
        .transition(reduceMotion ? .opacity : .move(edge: edge).combined(with: .opacity))
        .task(id: "\(toast.id)-\(hovering)") {
            guard !hovering else { return }
            if voiceOver, toast.actionLabel != nil { return }
            try? await Task.sleep(for: toast.duration)
            if !Task.isCancelled { onDismiss() }
        }
    }
}

/// Overlay stack rendering all active toasts from a `MevToastStore`.
public struct MevToastOverlay: View {
    public let store: MevToastStore
    public var alignment: Alignment = .bottomTrailing

    public init(store: MevToastStore, alignment: Alignment = .bottomTrailing) {
        self.store = store
        self.alignment = alignment
    }

    public var body: some View {
        if !store.toasts.isEmpty {
            VStack(spacing: MevSpacing.xs) {
                ForEach(store.toasts) { toast in
                    MevToastCapsule(
                        toast: toast,
                        edge: alignment == .top || alignment == .topLeading || alignment == .topTrailing ? .top : .bottom
                    ) {
                        store.dismiss(toast.id)
                    }
                }
            }
            .padding(MevSpacing.m)
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: alignment)
            .allowsHitTesting(true)
        }
    }
}
