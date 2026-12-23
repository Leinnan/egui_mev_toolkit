import SwiftUI
#if os(macOS)
import AppKit
#endif

/// Resizable two-pane split container (side-by-side or stacked) with a
/// draggable divider clamped to 15%–85%.
public struct MevSplitPane<First: View, Second: View>: View {
    public let stacked: Bool
    @Binding public var percent: Double
    public var onCommit: ((Double) -> Void)?
    @ViewBuilder public let first: () -> First
    @ViewBuilder public let second: () -> Second

    @State private var draggingPercent: Double?

    #if os(iOS)
    private let dividerHit: CGFloat = 16
    #else
    private let dividerHit: CGFloat = 6
    #endif

    public init(
        stacked: Bool = false,
        percent: Binding<Double>,
        onCommit: ((Double) -> Void)? = nil,
        @ViewBuilder first: @escaping () -> First,
        @ViewBuilder second: @escaping () -> Second
    ) {
        self.stacked = stacked
        self._percent = percent
        self.onCommit = onCommit
        self.first = first
        self.second = second
    }

    public var body: some View {
        GeometryReader { geo in
            let total = stacked ? geo.size.height : geo.size.width
            let activePercent = (draggingPercent ?? percent).clampedSplit
            let firstSize = max(0, total * activePercent / 100 - dividerHit / 2)
            let layout = stacked ? AnyLayout(VStackLayout(spacing: 0)) : AnyLayout(HStackLayout(spacing: 0))
            layout {
                first()
                    .frame(width: stacked ? nil : firstSize, height: stacked ? firstSize : nil)
                dividerHandle(total: total)
                second()
            }
            .coordinateSpace(name: "mev-split-pane")
        }
    }

    private func dividerHandle(total: CGFloat) -> some View {
        ZStack {
            Color.clear
            Rectangle()
                .fill(Color.mevSeparator)
                .frame(width: stacked ? nil : 1, height: stacked ? 1 : nil)
            #if os(iOS)
            Capsule()
                .fill(.secondary)
                .frame(width: stacked ? 36 : 4, height: stacked ? 4 : 36)
            #endif
        }
        .frame(width: stacked ? nil : dividerHit, height: stacked ? dividerHit : nil)
        .contentShape(Rectangle())
        #if os(macOS)
        .onHover { inside in
            if inside {
                (stacked ? NSCursor.resizeUpDown : NSCursor.resizeLeftRight).push()
            } else {
                NSCursor.pop()
            }
        }
        #endif
        .gesture(
            DragGesture(minimumDistance: 1, coordinateSpace: .named("mev-split-pane"))
                .onChanged { drag in
                    guard total > 0 else { return }
                    let position = stacked ? drag.location.y : drag.location.x
                    let next = (position / total * 100).clampedSplit
                    draggingPercent = next
                    percent = next
                }
                .onEnded { _ in
                    if let final = draggingPercent {
                        percent = final
                        onCommit?(final)
                    }
                    draggingPercent = nil
                }
        )
        .accessibilityLabel("Split pane divider")
    }
}

private extension Double {
    var clampedSplit: Double { min(85, max(15, self)) }
}
