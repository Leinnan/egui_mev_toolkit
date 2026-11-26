use std::{
    fmt,
    sync::{Arc, Mutex, PoisonError},
};

type Callback = Arc<dyn Fn() + Send + Sync>;

/// A callback that can be shared with workers before the UI is ready.
#[derive(Clone, Default)]
pub struct Waker {
    callback: Arc<Mutex<Option<Callback>>>,
}

impl fmt::Debug for Waker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Waker").finish_non_exhaustive()
    }
}

impl Waker {
    /// Set or replace the callback shared by every clone.
    pub fn bind(&self, callback: impl Fn() + Send + Sync + 'static) {
        let previous = self
            .callback
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .replace(Arc::new(callback));
        drop(previous);
    }

    /// Call the current callback, if bound.
    pub fn wake(&self) {
        let callback = self
            .callback
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        if let Some(callback) = callback {
            callback();
        }
    }
}
