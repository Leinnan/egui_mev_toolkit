//! egui adapter for periodic background polling.

use std::time::Duration;

use egui::Context;

/// Polls for changes and schedules egui repaints.
pub struct Poller<T>(mev_tasks_core::Poller<T>);

impl<T: PartialEq + Clone + Send + 'static> Poller<T> {
    /// Begin polling for changes from the value currently displayed.
    pub fn start(
        ctx: &Context,
        interval: Duration,
        initial: T,
        poll: impl FnMut() -> T + Send + 'static,
    ) -> Self {
        let ctx = ctx.clone();
        Self(mev_tasks_core::Poller::start(
            move |delay| ctx.request_repaint_after(delay),
            interval,
            initial,
            poll,
        ))
    }

    #[cfg(test)]
    fn start_inline(
        ctx: &Context,
        interval: Duration,
        initial: T,
        poll: impl FnMut() -> T + Send + 'static,
    ) -> Self {
        let ctx = ctx.clone();
        Self(mev_tasks_core::Poller::start_inline(
            move |delay| ctx.request_repaint_after(delay),
            interval,
            initial,
            poll,
        ))
    }

    /// Check as soon as possible.
    pub fn refresh_now(&self) {
        self.0.refresh_now();
    }

    /// Take the latest changed value.
    pub fn latest(&self) -> Option<T> {
        self.0.latest()
    }
}

#[cfg(test)]
mod tests {
    use std::{
        sync::{
            Arc,
            atomic::{AtomicI32, Ordering},
            mpsc::{self, RecvTimeoutError},
        },
        time::Duration,
    };

    use super::Poller;
    use crate::test_support::{TIMEOUT, repaint_signal};

    const LONG: Duration = Duration::from_secs(3600);

    #[test]
    fn stops_when_dropped_without_waiting_for_the_interval() {
        let ctx = egui::Context::default();
        let (alive, thread_gone) = mpsc::channel::<()>();
        let poller = Poller::start(&ctx, LONG, 0, move || {
            let _alive = &alive;
            0
        });
        drop(poller);
        assert_eq!(
            thread_gone.recv_timeout(TIMEOUT),
            Err(RecvTimeoutError::Disconnected)
        );
    }

    #[test]
    fn stops_when_dropped_mid_poll() {
        let ctx = egui::Context::default();
        let (entered_tx, entered) = mpsc::channel();
        let (go, go_rx) = mpsc::channel::<()>();
        let poller = Poller::start(&ctx, LONG, 0, move || {
            let _ = entered_tx.send(());
            let _ = go_rx.recv_timeout(TIMEOUT);
            1
        });
        poller.refresh_now();
        entered.recv_timeout(TIMEOUT).expect("polling");
        drop(poller);
        drop(go);
        assert_eq!(
            entered.recv_timeout(TIMEOUT),
            Err(RecvTimeoutError::Disconnected)
        );
    }

    #[test]
    fn polls_on_the_interval_and_wakes() {
        let ctx = egui::Context::default();
        let repainted = repaint_signal(&ctx);
        let poller = Poller::start(&ctx, Duration::from_millis(1), 0, || 1);
        repainted.recv_timeout(TIMEOUT).expect("woken");
        assert_eq!(poller.latest(), Some(1), "ready before the wake");
        assert_eq!(poller.latest(), None);
    }

    #[test]
    fn an_unchanged_value_neither_reports_nor_wakes() {
        let ctx = egui::Context::default();
        let repainted = repaint_signal(&ctx);
        let (entered_tx, entered) = mpsc::channel();
        let (go, go_rx) = mpsc::channel::<()>();
        let calls = AtomicI32::new(0);
        let poller = Poller::start(&ctx, LONG, 0, move || {
            let call = calls.fetch_add(1, Ordering::SeqCst);
            entered_tx.send(call).expect("test is waiting");
            go_rx.recv_timeout(TIMEOUT).expect("test releases");
            // The first call returns the initial value, the second a new one.
            call
        });

        poller.refresh_now();
        assert_eq!(entered.recv_timeout(TIMEOUT), Ok(0));
        go.send(()).expect("polling");

        // The second call starting means the first one is fully dealt with.
        poller.refresh_now();
        assert_eq!(entered.recv_timeout(TIMEOUT), Ok(1));
        assert!(repainted.try_recv().is_err(), "nothing changed");
        assert_eq!(poller.latest(), None);

        go.send(()).expect("polling");
        repainted.recv_timeout(TIMEOUT).expect("woken");
        assert_eq!(poller.latest(), Some(1));
    }

    #[test]
    fn keeps_only_the_newest_value() {
        let ctx = egui::Context::default();
        let (entered_tx, entered) = mpsc::channel();
        let (go, go_rx) = mpsc::channel::<()>();
        let calls = AtomicI32::new(0);
        let poller = Poller::start(&ctx, LONG, 0, move || {
            let call = calls.fetch_add(1, Ordering::SeqCst) + 1;
            entered_tx.send(call).expect("test is waiting");
            let _ = go_rx.recv_timeout(TIMEOUT);
            call
        });
        go.send(()).expect("polling");
        go.send(()).expect("polling");
        for call in 1..=3 {
            poller.refresh_now();
            assert_eq!(entered.recv_timeout(TIMEOUT), Ok(call));
        }
        // The third call is waiting on `go`, so the first two are published.
        assert_eq!(poller.latest(), Some(2));
        assert_eq!(poller.latest(), None);
    }

    /// The path the web build takes.
    #[test]
    fn inline_polls_from_latest_once_due() {
        let ctx = egui::Context::default();
        let repainted = repaint_signal(&ctx);
        let value = Arc::new(AtomicI32::new(0));
        let polled = Arc::clone(&value);
        let poller = Poller::start_inline(&ctx, Duration::ZERO, 0, move || {
            polled.load(Ordering::SeqCst)
        });
        repainted.try_recv().expect("asks for a frame to poll in");

        assert_eq!(poller.latest(), None, "unchanged");
        value.store(1, Ordering::SeqCst);
        assert_eq!(poller.latest(), Some(1));
        assert_eq!(poller.latest(), None);
    }

    #[test]
    fn inline_waits_for_the_interval_unless_refreshed() {
        let ctx = egui::Context::default();
        let poller = Poller::start_inline(&ctx, LONG, 0, || 1);
        assert_eq!(poller.latest(), None, "not due");
        poller.refresh_now();
        assert_eq!(poller.latest(), Some(1));
    }
}
