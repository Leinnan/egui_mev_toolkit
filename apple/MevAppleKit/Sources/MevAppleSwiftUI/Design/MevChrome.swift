import SwiftUI

public extension View {
    /// Liquid Glass card on iOS/macOS 26+, `.regularMaterial` card with subtle
    /// hairline border and shadow on earlier OS versions.
    @ViewBuilder
    func mevGlassCard(
        cornerRadius: CGFloat = MevRadius.card,
        tint: Color? = nil,
        interactive: Bool = false
    ) -> some View {
        if #available(iOS 26.0, macOS 26.0, *) {
            let base = tint.map { Glass.regular.tint($0) } ?? Glass.regular
            glassEffect(
                interactive ? base.interactive() : base,
                in: RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
            )
        } else {
            background(
                RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
                    .fill(.regularMaterial)
                    .overlay {
                        if let tint {
                            RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
                                .fill(tint.opacity(0.14))
                        }
                    }
            )
            .overlay(
                RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
                    .strokeBorder((tint ?? Color.primary).opacity(tint == nil ? 0.08 : 0.22), lineWidth: 1)
            )
            .shadow(color: .black.opacity(0.12), radius: 10, y: 4)
        }
    }

    /// Liquid Glass capsule pill on iOS/macOS 26+, `.regularMaterial` capsule fallback.
    @ViewBuilder
    func mevGlassPill(tint: Color? = nil, interactive: Bool = true) -> some View {
        if #available(iOS 26.0, macOS 26.0, *) {
            let base = tint.map { Glass.regular.tint($0) } ?? Glass.regular
            glassEffect(interactive ? base.interactive() : base, in: .capsule)
        } else {
            background(
                Capsule()
                    .fill(.regularMaterial)
                    .overlay {
                        if let tint {
                            Capsule().fill(tint.opacity(0.14))
                        }
                    }
            )
            .overlay(Capsule().strokeBorder((tint ?? Color.primary).opacity(tint == nil ? 0.08 : 0.22), lineWidth: 1))
            .shadow(color: .black.opacity(0.10), radius: 8, y: 3)
        }
    }

    /// Liquid Glass circle on iOS/macOS 26+, `.regularMaterial` circle fallback.
    @ViewBuilder
    func mevGlassCircle(tint: Color? = nil, interactive: Bool = true) -> some View {
        if #available(iOS 26.0, macOS 26.0, *) {
            let base = tint.map { Glass.regular.tint($0) } ?? Glass.regular
            glassEffect(interactive ? base.interactive() : base, in: .circle)
        } else {
            background(
                Circle()
                    .fill(.regularMaterial)
                    .overlay {
                        if let tint {
                            Circle().fill(tint.opacity(0.14))
                        }
                    }
            )
            .overlay(Circle().strokeBorder((tint ?? Color.primary).opacity(tint == nil ? 0.08 : 0.22), lineWidth: 1))
        }
    }

    /// Opaque grouped-content card for dense lists on a plain background.
    func mevSurfaceCard(cornerRadius: CGFloat = MevRadius.card) -> some View {
        background(
            Color.mevSecondaryGroupedBackground,
            in: RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
        )
    }
}
