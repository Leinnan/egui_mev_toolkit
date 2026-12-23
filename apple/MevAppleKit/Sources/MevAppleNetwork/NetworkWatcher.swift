import Foundation
import Network

/// Snapshot of the device's current network path.
public struct NetworkPathSnapshot: Equatable, Sendable {
    public let status: NWPath.Status
    public let interfaces: [NWInterface.InterfaceType]

    public var isSatisfied: Bool { status == .satisfied }

    public init(status: NWPath.Status, interfaces: [NWInterface.InterfaceType]) {
        self.status = status
        self.interfaces = interfaces
    }
}

/// Observes `NWPathMonitor` changes with initial-report suppression,
/// optional debouncing (to avoid thrashing on Wi-Fi assist flaps),
/// and a `refresh()` method after app suspension.
public final class NetworkWatcher: @unchecked Sendable {
    private let monitor = NWPathMonitor()
    private let queue: DispatchQueue
    private let debounce: Duration?
    private var last: NetworkPathSnapshot?
    private var started = false
    private var debounceTask: Task<Void, Never>?
    private var onOnline: (@MainActor @Sendable (Bool) -> Void)?
    private var onChange: (@MainActor @Sendable (NetworkPathSnapshot) -> Void)?

    public init(label: String = "mev.network", debounce: Duration? = nil) {
        self.queue = DispatchQueue(label: label)
        self.debounce = debounce
    }

    deinit {
        debounceTask?.cancel()
        monitor.cancel()
    }

    /// Start monitoring. `online` fires on the initial report and whenever
    /// connectivity transitions; `changed` fires only on changes *after* the first report.
    public func start(
        online: @escaping @MainActor @Sendable (Bool) -> Void = { _ in },
        changed: @escaping @MainActor @Sendable (NetworkPathSnapshot) -> Void
    ) {
        queue.async { [weak self] in
            guard let self, !self.started else { return }
            self.started = true
            self.onOnline = online
            self.onChange = changed
            self.monitor.pathUpdateHandler = { [weak self] path in
                self?.handle(path)
            }
            self.monitor.start(queue: self.queue)
        }
    }

    /// Re-emit the current connectivity status (useful on foreground resume
    /// when a path change occurred while suspended).
    public func refresh() {
        queue.async { [weak self] in
            guard let self, self.started, let onOnline = self.onOnline else { return }
            let path = self.monitor.currentPath
            let snapshot = NetworkPathSnapshot(
                status: path.status,
                interfaces: path.availableInterfaces.map(\.type)
            )
            self.last = snapshot
            let satisfied = snapshot.isSatisfied
            Task { @MainActor in onOnline(satisfied) }
        }
    }

    public func stop() {
        queue.async { [weak self] in
            guard let self else { return }
            self.debounceTask?.cancel()
            self.debounceTask = nil
            self.monitor.cancel()
            self.started = false
        }
    }

    private func handle(_ path: NWPath) {
        let snapshot = NetworkPathSnapshot(
            status: path.status,
            interfaces: path.availableInterfaces.map(\.type)
        )
        let previous = last
        last = snapshot

        if let onOnline, previous?.isSatisfied != snapshot.isSatisfied {
            let satisfied = snapshot.isSatisfied
            Task { @MainActor in onOnline(satisfied) }
        }

        // First report is the starting state, not a change.
        guard let previous, previous != snapshot, let onChange else { return }

        if let debounce {
            debounceTask?.cancel()
            debounceTask = Task {
                try? await Task.sleep(for: debounce)
                guard !Task.isCancelled else { return }
                await onChange(snapshot)
            }
        } else {
            Task { @MainActor in onChange(snapshot) }
        }
    }
}
