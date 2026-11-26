//! egui adapter for keyed background jobs.

use std::hash::Hash;

use egui::Context;

/// A bounded worker that requests an egui repaint when a result is ready.
pub struct KeyedWorker<K, V>(mev_tasks_core::KeyedWorker<K, V>);

impl<K, V> KeyedWorker<K, V>
where
    K: Eq + Hash + Clone + Send + 'static,
    V: Send + 'static,
{
    /// Create a worker with a bound on the number of pending keys.
    #[must_use]
    pub fn new(
        threads: usize,
        queue_bound: usize,
        work: impl Fn(&K) -> V + Send + Sync + 'static,
    ) -> Self {
        Self(mev_tasks_core::KeyedWorker::new(threads, queue_bound, work))
    }

    /// Submit a key if it is eligible, waking egui after the result is queued.
    pub fn submit(&mut self, key: K, ctx: &Context) -> bool {
        let ctx = ctx.clone();
        self.0.submit(key, move || ctx.request_repaint())
    }

    /// Take completed results in completion order.
    pub fn drain(&mut self) -> Vec<(K, V)> {
        self.0.drain()
    }

    /// Forget queued and running work, discarding stale results.
    pub fn invalidate(&mut self) {
        self.0.invalidate();
    }

    /// Whether this key is queued, running, or waiting to be drained.
    #[must_use]
    pub fn is_pending(&self, key: &K) -> bool {
        self.0.is_pending(key)
    }

    /// How many keys are in flight.
    #[must_use]
    pub fn pending_len(&self) -> usize {
        self.0.pending_len()
    }
}

#[cfg(test)]
mod tests {
    use super::KeyedWorker;
    use crate::test_support::{TIMEOUT, repaint_signal};

    #[test]
    fn a_finished_result_wakes_the_context() {
        let ctx = egui::Context::default();
        let repainted = repaint_signal(&ctx);
        let mut worker = KeyedWorker::new(1, 8, |key: &i32| key * 2);
        worker.submit(21, &ctx);
        repainted.recv_timeout(TIMEOUT).expect("woken");
        assert_eq!(worker.drain(), vec![(21, 42)], "ready before the wake");
    }
}
