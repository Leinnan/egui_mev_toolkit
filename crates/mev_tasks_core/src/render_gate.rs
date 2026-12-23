//! Frame-paced render notification coalescing gate.
//!
//! The first notification of a burst fires immediately and opens a coalescing
//! window. Additional notifications during the window are collapsed into one
//! follow-up flush when the window closes.

use web_time::Duration;

/// Default coalescing window (roughly one 60 Hz frame).
pub const DEFAULT_WINDOW: Duration = Duration::from_millis(16);

/// Action the caller should take after calling [`RenderGate::request`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateAction {
    /// Emit a render notification immediately.
    NotifyNow,
    /// Schedule a call to [`RenderGate::flush`] after the given duration.
    ScheduleFlush(Duration),
    /// A flush is already scheduled; do nothing.
    Suppressed,
}

/// Coalesces bursts of render notifications without owning a runtime or thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderGate {
    window: Duration,
    open: bool,
    waiting: bool,
}

impl Default for RenderGate {
    fn default() -> Self {
        Self::new(DEFAULT_WINDOW)
    }
}

impl RenderGate {
    /// Create a gate with the given coalescing `window`.
    #[must_use]
    pub const fn new(window: Duration) -> Self {
        Self {
            window,
            open: false,
            waiting: false,
        }
    }

    /// Record a render request and return what the caller should do next.
    pub fn request(&mut self) -> GateAction {
        if !self.open {
            self.open = true;
            self.waiting = false;
            GateAction::NotifyNow
        } else if !self.waiting {
            self.waiting = true;
            GateAction::ScheduleFlush(self.window)
        } else {
            GateAction::Suppressed
        }
    }

    /// Close the active window and report whether a suppressed notification
    /// should now be emitted.
    pub fn flush(&mut self) -> bool {
        let emit = self.waiting;
        self.open = false;
        self.waiting = false;
        emit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_fires_immediately_burst_coalesces_and_rearms() {
        let mut gate = RenderGate::new(Duration::from_millis(16));
        assert_eq!(gate.request(), GateAction::NotifyNow);
        assert_eq!(
            gate.request(),
            GateAction::ScheduleFlush(Duration::from_millis(16))
        );
        assert_eq!(gate.request(), GateAction::Suppressed);
        assert_eq!(gate.request(), GateAction::Suppressed);
        assert!(gate.flush());
        // Gate is re-armed after flushing.
        assert_eq!(gate.request(), GateAction::NotifyNow);
        assert!(!gate.flush());
    }
}
