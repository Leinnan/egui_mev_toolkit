//! FIFO event delivery with an optional notification callback.

use std::sync::{Arc, OnceLock, mpsc};

struct Callback(Box<dyn Fn() + Send + Sync>);

impl std::fmt::Debug for Callback {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Callback")
    }
}

/// The sending half, cloned into callbacks and threads.
#[derive(Debug)]
pub struct EventSender<E> {
    tx: mpsc::Sender<E>,
    callback: Arc<OnceLock<Callback>>,
}

impl<E> Clone for EventSender<E> {
    fn clone(&self) -> Self {
        Self {
            tx: self.tx.clone(),
            callback: Arc::clone(&self.callback),
        }
    }
}

impl<E> EventSender<E> {
    /// Queue `event` and wake the UI.
    pub fn send(&self, event: E) {
        // The inbox lives as long as the app; a failed send means it is
        // shutting down, when the event no longer matters.
        if self.tx.send(event).is_ok()
            && let Some(callback) = self.callback.get()
        {
            (callback.0)();
        }
    }
}

/// The receiving half, owned by the app.
#[derive(Debug)]
pub struct EventInbox<E> {
    rx: mpsc::Receiver<E>,
    callback: Arc<OnceLock<Callback>>,
}

impl<E> EventInbox<E> {
    /// Let senders wake the UI from now on. Only the first call has an effect.
    /// Events sent earlier stay queued for the next [`drain`](Self::drain).
    pub fn attach(&self, wake: impl Fn() + Send + Sync + 'static) {
        let _ = self.callback.set(Callback(Box::new(wake)));
    }

    /// Every event sent since the last call, oldest first.
    pub fn drain(&self) -> Vec<E> {
        self.rx.try_iter().collect()
    }
}

/// A connected sender and inbox.
#[must_use]
pub fn channel<E>() -> (EventSender<E>, EventInbox<E>) {
    let (tx, rx) = mpsc::channel();
    let callback = Arc::new(OnceLock::new());
    (
        EventSender {
            tx,
            callback: Arc::clone(&callback),
        },
        EventInbox { rx, callback },
    )
}
