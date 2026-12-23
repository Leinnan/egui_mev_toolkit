import Foundation

/// Coalesces bursts of `onRender` / `onViewDirty` notifications into a single
/// refresh callback per window (or next main-actor turn when `window` is `nil`).
@MainActor
public final class RefreshCoalescer {
    private let window: Duration?
    private let action: @MainActor () -> Void
    private var scheduled = false
    private var task: Task<Void, Never>?

    public init(window: Duration? = .milliseconds(16), action: @escaping @MainActor () -> Void) {
        self.window = window
        self.action = action
    }

    /// Request a refresh. Calls arriving before the scheduled run are coalesced;
    /// calls arriving *during* `action` schedule one follow-up refresh.
    public func schedule() {
        guard !scheduled else { return }
        scheduled = true
        if let window {
            task = Task { [weak self] in
                try? await Task.sleep(for: window)
                guard !Task.isCancelled, let self else { return }
                self.fire()
            }
        } else {
            DispatchQueue.main.async { [weak self] in
                self?.fire()
            }
        }
    }

    public func cancel() {
        task?.cancel()
        task = nil
        scheduled = false
    }

    private func fire() {
        scheduled = false
        task = nil
        action()
    }
}
