//! Typed delivery of effects from a Crux app to its shell, plus an optional
//! panic-safe FFI bridge (`bridge` feature) and deterministic schema hashing.

use std::{
    collections::VecDeque,
    sync::{Mutex, PoisonError},
};

use crux_core::render::RenderOperation;
use mev_tasks_core::Invalidation;

#[cfg(feature = "bridge")]
pub mod bridge;

/// Deterministic 64-bit FNV-1a hex fingerprint (16 lowercase hex chars).
///
/// Used by `mev_crux_codegen` and native shells to detect mismatched generated
/// `SharedTypes` vs compiled Rust bridge binaries at startup.
#[must_use]
pub fn fnv1a_hex(data: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in data {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Effects waiting for the UI thread, plus a coalesced render notification.
/// The owner supplies the wake callback and chooses when to read the view.
pub struct ShellInbox<E> {
    render: Invalidation,
    effects: Mutex<VecDeque<E>>,
}

impl<E> Default for ShellInbox<E> {
    fn default() -> Self {
        Self {
            render: Invalidation::default(),
            effects: Mutex::default(),
        }
    }
}

impl<E> ShellInbox<E> {
    /// Record a render request. A burst needs only one wake until the next read.
    pub fn render(&self, _operation: RenderOperation, wake: impl FnOnce()) {
        if self.render.invalidate() {
            wake();
        }
    }

    /// Queue a shell effect before waking the UI.
    pub fn push(&self, effect: E, wake: impl FnOnce()) {
        self.effects
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push_back(effect);
        wake();
    }

    /// If a render is pending, clear it before asking the core for its view.
    pub fn take_view<V>(&self, view: impl FnOnce() -> V) -> Option<V> {
        self.render.take().then(view)
    }

    /// Take the pending effects in the order they were queued.
    pub fn drain(&self) -> Vec<E> {
        let effects =
            std::mem::take(&mut *self.effects.lock().unwrap_or_else(PoisonError::into_inner));
        effects.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_coalesce_without_losing_effects_or_changes_during_view() {
        let inbox = ShellInbox::default();
        inbox.render(RenderOperation, || {});
        inbox.push("dialog", || {});
        inbox.render(RenderOperation, || panic!("already scheduled"));
        inbox.push("platform", || {});
        assert_eq!(inbox.drain(), ["dialog", "platform"]);
        assert_eq!(
            inbox.take_view(|| {
                inbox.render(RenderOperation, || {});
                1
            }),
            Some(1)
        );
        assert_eq!(inbox.take_view(|| 2), Some(2));
        assert_eq!(inbox.take_view(|| 3), None);
        assert!(inbox.drain().is_empty());
    }

    #[test]
    fn fnv1a_hex_is_stable() {
        assert_eq!(fnv1a_hex(b""), "cbf29ce484222325");
        assert_eq!(fnv1a_hex(b"hello"), "a430d84680aabd0b");
    }
}
