//! A bounded buffer for log lines.

use std::{
    collections::VecDeque,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

/// The most recent log lines, oldest first. Clones share one buffer, so the
/// logger and the UI can each hold one.
#[derive(Clone, Debug)]
pub struct LogBuffer {
    inner: Arc<Mutex<Lines>>,
}

#[derive(Debug)]
struct Lines {
    lines: VecDeque<String>,
    capacity: usize,
}

impl LogBuffer {
    /// An empty buffer that keeps the newest `capacity` lines (at least one).
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        let capacity = capacity.max(1);
        Self {
            inner: Arc::new(Mutex::new(Lines {
                lines: VecDeque::new(),
                capacity,
            })),
        }
    }

    /// Add a line, dropping the oldest once the buffer is full. Apps can add
    /// their own events here, next to what the logger captures.
    pub fn push(&self, line: impl Into<String>) {
        let mut inner = self.lock();
        if inner.lines.len() == inner.capacity {
            inner.lines.pop_front();
        }
        inner.lines.push_back(line.into());
    }

    /// How many lines are held.
    #[must_use]
    pub fn len(&self) -> usize {
        self.lock().lines.len()
    }

    /// Whether no lines are held.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.lock().lines.is_empty()
    }

    /// The viewer's body: the newest `limit` lines, oldest first, one per line,
    /// ready for one selectable label.
    #[must_use]
    pub fn tail(&self, limit: usize) -> String {
        let inner = self.lock();
        let start = inner.lines.len().saturating_sub(limit);
        join(inner.lines.iter().skip(start))
    }

    /// Every line, oldest first, one per line.
    #[must_use]
    pub fn all(&self) -> String {
        join(self.lock().lines.iter())
    }

    /// A snapshot of the buffer with line boundaries intact.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        self.lock().lines.iter().cloned().collect()
    }

    fn lock(&self) -> MutexGuard<'_, Lines> {
        // A panic elsewhere can't leave the queue half-updated in a way that
        // matters, and losing the log right after a panic would be the worst time.
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn join<'a>(lines: impl Iterator<Item = &'a String>) -> String {
    let mut out = String::new();
    for (index, line) in lines.enumerate() {
        if index > 0 {
            out.push('\n');
        }
        out.push_str(line);
    }
    out
}
