import SwiftUI

/// Reusable error banner with warning icon, optional headline, message, and
/// Dynamic-Type-adaptive Retry / Dismiss buttons.
public struct MevErrorBanner: View {
    public let title: String?
    public let message: String
    public let retryTitle: String
    public let onRetry: (() -> Void)?
    public let onDismiss: (() -> Void)?

    @Environment(\.dynamicTypeSize) private var dynamicTypeSize

    public init(
        title: String? = nil,
        message: String,
        retryTitle: String = "Try Again",
        onRetry: (() -> Void)? = nil,
        onDismiss: (() -> Void)? = nil
    ) {
        self.title = title
        self.message = message
        self.retryTitle = retryTitle
        self.onRetry = onRetry
        self.onDismiss = onDismiss
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: MevSpacing.s) {
            HStack(alignment: .firstTextBaseline, spacing: MevSpacing.s) {
                Image(systemName: "exclamationmark.triangle.fill")
                    .foregroundStyle(.red)
                    .font(.title3)

                VStack(alignment: .leading, spacing: 2) {
                    if let title {
                        Text(title).font(.subheadline.weight(.semibold))
                    }
                    Text(message)
                        .font(title == nil ? .subheadline : .footnote)
                        .foregroundStyle(title == nil ? .primary : .secondary)
                }
                .multilineTextAlignment(.leading)
                .frame(maxWidth: .infinity, alignment: .leading)
                .fixedSize(horizontal: false, vertical: true)
            }

            if onRetry != nil || onDismiss != nil {
                let layout = dynamicTypeSize.isAccessibilitySize
                    ? AnyLayout(VStackLayout(alignment: .leading, spacing: MevSpacing.xs))
                    : AnyLayout(HStackLayout(spacing: MevSpacing.xs))
                layout {
                    if !dynamicTypeSize.isAccessibilitySize { Spacer() }
                    if let onDismiss {
                        Button("Dismiss", action: onDismiss)
                            .buttonStyle(.bordered)
                    }
                    if let onRetry {
                        Button(action: onRetry) {
                            Label(retryTitle, systemImage: "arrow.clockwise")
                        }
                        .buttonStyle(.borderedProminent)
                        .tint(.red)
                    }
                }
                .controlSize(.small)
            }
        }
        .padding(MevSpacing.m)
        .mevGlassCard(cornerRadius: MevRadius.control, tint: .red)
        .transition(MevAnimation.bannerFromTop)
        .accessibilityElement(children: .contain)
    }
}

/// Compact status callout card with tinted icon well, title, summary,
/// optional expandable details, and custom action slot.
public struct MevStatusCallout<Actions: View>: View {
    public let systemImage: String
    public let title: String
    public let summary: String
    public let details: String?
    public let tone: MevStatusTone
    @ViewBuilder public let actions: () -> Actions

    @State private var showDetails = false

    public init(
        systemImage: String,
        title: String,
        summary: String,
        details: String? = nil,
        tone: MevStatusTone = .warning,
        @ViewBuilder actions: @escaping () -> Actions
    ) {
        self.systemImage = systemImage
        self.title = title
        self.summary = summary
        self.details = details
        self.tone = tone
        self.actions = actions
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: MevSpacing.s) {
            HStack(alignment: .top, spacing: MevSpacing.s) {
                Image(systemName: systemImage)
                    .font(.title3.weight(.semibold))
                    .foregroundStyle(tone.color)
                    .frame(width: 40, height: 40)
                    .background(tone.color.opacity(0.14), in: RoundedRectangle(cornerRadius: MevRadius.small + 2, style: .continuous))
                    .accessibilityHidden(true)

                VStack(alignment: .leading, spacing: 3) {
                    Text(title).font(.headline)
                    Text(summary)
                        .font(.subheadline)
                        .foregroundStyle(.secondary)
                        .fixedSize(horizontal: false, vertical: true)

                    if let details, !details.isEmpty {
                        if showDetails {
                            Text(details)
                                .font(.footnote)
                                .foregroundStyle(.secondary)
                                .fixedSize(horizontal: false, vertical: true)
                                .padding(.top, 2)
                                .transition(.opacity)
                        }
                        Button(showDetails ? "Less" : "Details") {
                            MevAnimation.withConditional(MevAnimation.smooth) { showDetails.toggle() }
                        }
                        .font(.footnote.weight(.semibold))
                        .buttonStyle(.borderless)
                        .padding(.top, 2)
                    }
                }
                Spacer(minLength: 0)
            }
            actions()
        }
        .padding(MevSpacing.m)
        .frame(maxWidth: .infinity, alignment: .leading)
        .mevSurfaceCard()
        .accessibilityElement(children: .contain)
    }
}

public extension MevStatusCallout where Actions == EmptyView {
    init(
        systemImage: String,
        title: String,
        summary: String,
        details: String? = nil,
        tone: MevStatusTone = .warning
    ) {
        self.init(systemImage: systemImage, title: title, summary: summary, details: details, tone: tone) {
            EmptyView()
        }
    }
}

/// Data-driven connection status banner (offline, connecting, waiting countdown, disconnected).
public struct MevConnectionBanner: View {
    public enum State: Equatable, Sendable {
        case offline
        case connecting
        case reconnecting
        case waiting(retryAt: Date)
        case disconnected
    }

    public let state: State
    public let detail: String?
    public let actionLabel: String?
    public let onAction: (() -> Void)?

    public init(
        state: State,
        detail: String? = nil,
        actionLabel: String? = nil,
        onAction: (() -> Void)? = nil
    ) {
        self.state = state
        self.detail = detail
        self.actionLabel = actionLabel
        self.onAction = onAction
    }

    private var tint: Color {
        switch state {
        case .offline, .disconnected: .gray
        case .connecting, .reconnecting, .waiting: .orange
        }
    }

    public var body: some View {
        HStack(alignment: .center, spacing: MevSpacing.s) {
            iconView
                .foregroundStyle(tint)
                .mevIconColumn(MevSize.rowIcon)
            VStack(alignment: .leading, spacing: MevSpacing.xxs) {
                headline.font(.footnote.weight(.semibold))
                if let detail, !detail.isEmpty {
                    Text(detail)
                        .font(.caption)
                        .lineLimit(4)
                        .foregroundStyle(.secondary)
                }
            }
            Spacer(minLength: 0)
            if let actionLabel, let onAction {
                Button(actionLabel, action: onAction)
                    .font(.footnote.weight(.semibold))
                    .buttonStyle(.bordered)
                    .controlSize(.small)
            }
        }
        .padding(.horizontal, MevSpacing.l)
        .padding(.vertical, MevSpacing.m)
        .mevGlassCard(cornerRadius: MevRadius.card, tint: tint)
        .accessibilityElement(children: .combine)
        .transition(MevAnimation.bannerFromTop)
    }

    @ViewBuilder
    private var iconView: some View {
        switch state {
        case .offline: Image(systemName: "wifi.slash")
        case .waiting: Image(systemName: "arrow.triangle.2.circlepath")
        case .connecting, .reconnecting: ProgressView().controlSize(.small)
        case .disconnected: Image(systemName: "bolt.horizontal.circle")
        }
    }

    @ViewBuilder
    private var headline: some View {
        switch state {
        case .offline:
            Text("No network")
        case .connecting:
            Text("Connecting…")
        case .reconnecting:
            Text("Reconnecting…")
        case .disconnected:
            Text("Disconnected")
        case .waiting(let retryAt):
            TimelineView(.periodic(from: .now, by: 1)) { context in
                let left = max(1, Int(retryAt.timeIntervalSince(context.date).rounded(.up)))
                Text("Reconnecting in \(left) s")
            }
        }
    }
}
