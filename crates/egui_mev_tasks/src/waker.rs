use egui::Context;

/// A clonable callback that requests an egui repaint once bound to a context.
#[derive(Clone, Debug, Default)]
pub struct RepaintWaker(mev_tasks_core::Waker);

impl RepaintWaker {
    /// Create an unbound waker.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Bind subsequent wake calls to this context.
    pub fn bind(&self, ctx: Context) {
        self.0.bind(move || ctx.request_repaint());
    }

    /// Repaint the bound context, if any.
    pub fn wake(&self) {
        self.0.wake();
    }
}

#[cfg(test)]
mod tests {
    use super::RepaintWaker;
    use crate::test_support::{TIMEOUT, repaint_signal};

    #[test]
    fn wake_before_bind_is_a_no_op() {
        let ctx = egui::Context::default();
        let repainted = repaint_signal(&ctx);
        let waker = RepaintWaker::new();
        waker.wake();
        assert!(repainted.try_recv().is_err(), "nothing bound yet");

        waker.bind(ctx);
        waker.wake();
        repainted.recv_timeout(TIMEOUT).expect("bound waker wakes");
    }

    #[test]
    fn clones_share_the_binding() {
        let ctx = egui::Context::default();
        let repainted = repaint_signal(&ctx);
        let waker = RepaintWaker::new();
        let clone = waker.clone();
        waker.bind(ctx);
        std::thread::spawn(move || clone.wake())
            .join()
            .expect("wake");
        repainted.recv_timeout(TIMEOUT).expect("clone wakes");
    }
}
