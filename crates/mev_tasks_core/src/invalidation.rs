use std::sync::atomic::{AtomicBool, Ordering};

/// A coalesced notification that a view needs to be read again.
#[derive(Debug, Default)]
pub struct Invalidation(AtomicBool);

impl Invalidation {
    /// Mark the view stale. Returns true when the caller needs to arrange a wake.
    pub fn invalidate(&self) -> bool {
        !self.0.swap(true, Ordering::AcqRel)
    }

    /// Clear the flag before reading the view. Changes during the read can wake
    /// the reader again.
    pub fn take(&self) -> bool {
        self.0.swap(false, Ordering::AcqRel)
    }
}

#[cfg(test)]
mod tests {
    use super::Invalidation;

    #[test]
    fn invalidation_during_read_can_schedule_another_read() {
        let pending = Invalidation::default();
        assert!(pending.invalidate());
        assert!(!pending.invalidate());
        assert!(pending.take());
        std::thread::scope(|scope| {
            assert!(scope.spawn(|| pending.invalidate()).join().unwrap());
        });
        assert!(pending.take());
        assert!(!pending.take());
    }
}
