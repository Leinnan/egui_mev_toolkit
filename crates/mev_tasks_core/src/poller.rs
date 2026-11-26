//! Background polling for state with no change notification. A short poll
//! notices changes without per-OS notification plumbing.

use std::{
    sync::{
        Arc, Mutex, PoisonError,
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    thread,
    time::Duration,
};

use web_time::Instant;

use crate::mailbox;

type Schedule = Arc<dyn Fn(Duration) + Send + Sync>;

/// Re-runs a closure on an interval and reports when its result changes, waking
/// the UI each time. Dropping this stops the polling.
///
/// Native builds poll on their own thread, which ends as soon as the `Poller`
/// is dropped, or when the closure returns if it's mid-poll. If the OS refuses
/// the thread nothing is ever reported.
///
/// The web build has no threads, so [`latest`](Self::latest) runs the closure
/// inline once the interval has passed, and the UI scheduler is asked to
/// call it. Keep the closure cheap there, as it holds up the frame.
pub struct Poller<T> {
    source: Source<T>,
}

enum Source<T> {
    Thread {
        values: mailbox::Receiver<T>,
        wake: Sender<()>,
    },
    Inline(Mutex<Inline<T>>),
}

impl<T> Poller<T>
where
    T: PartialEq + Clone + Send + 'static,
{
    /// Start polling. `initial` is the value the app already shows, so only
    /// real changes are reported. The first poll is one `interval` from now.
    pub fn start(
        schedule: impl Fn(Duration) + Send + Sync + 'static,
        interval: Duration,
        initial: T,
        poll: impl FnMut() -> T + Send + 'static,
    ) -> Self {
        if cfg!(target_arch = "wasm32") {
            Self::start_inline(schedule, interval, initial, poll)
        } else {
            Self::start_thread(schedule, interval, initial, poll)
        }
    }

    fn start_thread(
        schedule: impl Fn(Duration) + Send + Sync + 'static,
        interval: Duration,
        initial: T,
        poll: impl FnMut() -> T + Send + 'static,
    ) -> Self {
        let (value_tx, values) = mailbox::channel(1, |_| 0);
        let (wake, wake_rx) = mpsc::channel();
        // Dropping the result: without a thread `latest` just stays `None`.
        let _ = thread::Builder::new()
            .name("poller".into())
            .spawn(move || run(initial, poll, interval, &wake_rx, &value_tx, &schedule));
        Self {
            source: Source::Thread { values, wake },
        }
    }

    /// Run polling inline, scheduling calls to `latest` on the caller’s UI.
    pub fn start_inline(
        schedule: impl Fn(Duration) + Send + Sync + 'static,
        interval: Duration,
        initial: T,
        poll: impl FnMut() -> T + Send + 'static,
    ) -> Self {
        schedule(interval);
        Self {
            source: Source::Inline(Mutex::new(Inline {
                poll: Box::new(poll),
                last: initial,
                interval,
                last_poll: Instant::now(),
                refresh: false,
                schedule: Arc::new(schedule),
            })),
        }
    }

    /// Check now instead of at the next tick, after something that probably
    /// changed the value.
    pub fn refresh_now(&self) {
        match &self.source {
            Source::Thread { wake, .. } => {
                _ = wake.send(());
            }
            Source::Inline(inline) => {
                let mut inline = inline.lock().unwrap_or_else(PoisonError::into_inner);
                inline.refresh = true;
                let schedule = Arc::clone(&inline.schedule);
                drop(inline);
                schedule(Duration::ZERO);
            }
        }
    }

    /// The newest value since the last call, if it changed.
    pub fn latest(&self) -> Option<T> {
        match &self.source {
            Source::Thread { values, .. } => values.try_recv().ok(),
            Source::Inline(inline) => {
                let mut inline = inline.lock().unwrap_or_else(PoisonError::into_inner);
                let (value, delay) = inline.latest();
                let schedule = Arc::clone(&inline.schedule);
                drop(inline);
                schedule(delay);
                value
            }
        }
    }
}

fn run<T: PartialEq + Clone>(
    mut last: T,
    mut poll: impl FnMut() -> T,
    interval: Duration,
    wake: &Receiver<()>,
    values: &mailbox::Sender<T>,
    schedule: &impl Fn(Duration),
) {
    loop {
        match wake.recv_timeout(interval) {
            Ok(()) | Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        let value = poll();
        if value == last {
            continue;
        }
        last.clone_from(&value);
        if values.send(value).is_err() {
            return;
        }
        schedule(Duration::ZERO);
    }
}

struct Inline<T> {
    poll: Box<dyn FnMut() -> T + Send>,
    last: T,
    interval: Duration,
    last_poll: Instant,
    refresh: bool,
    schedule: Schedule,
}

impl<T: PartialEq + Clone> Inline<T> {
    fn latest(&mut self) -> (Option<T>, Duration) {
        // Every call asks for the next repaint, because a frame caused by
        // anything else replaces the one asked for earlier.
        let elapsed = self.last_poll.elapsed();
        if !self.refresh && elapsed < self.interval {
            return (None, self.interval - elapsed);
        }
        self.refresh = false;
        let value = (self.poll)();
        self.last_poll = Instant::now();
        if value == self.last {
            return (None, self.interval);
        }
        self.last.clone_from(&value);
        (Some(value), self.interval)
    }
}
