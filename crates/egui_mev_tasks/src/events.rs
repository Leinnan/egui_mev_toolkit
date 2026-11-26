//! egui adapter for FIFO event delivery.

pub use mev_tasks_core::EventSender;

/// An event inbox that can bind an egui repaint callback.
#[derive(Debug)]
pub struct EventInbox<E>(mev_tasks_core::EventInbox<E>);

impl<E> EventInbox<E> {
    /// Bind the first context for subsequent sends.
    pub fn attach(&self, ctx: &egui::Context) {
        let ctx = ctx.clone();
        self.0.attach(move || ctx.request_repaint());
    }

    /// Drain queued events in FIFO order.
    pub fn drain(&self) -> Vec<E> {
        self.0.drain()
    }
}

/// A connected sender and egui inbox.
#[must_use]
pub fn channel<E>() -> (EventSender<E>, EventInbox<E>) {
    let (sender, inbox) = mev_tasks_core::channel();
    (sender, EventInbox(inbox))
}

#[cfg(test)]
mod tests {
    use super::channel;
    use crate::test_support::{TIMEOUT, repaint_signal};

    #[test]
    fn events_arrive_in_order() {
        let (sender, inbox) = channel();
        sender.send("a.png");
        sender.send("b.png");
        assert_eq!(inbox.drain(), vec!["a.png", "b.png"]);
        assert_eq!(inbox.drain(), Vec::<&str>::new(), "drained");
    }

    #[test]
    fn sending_wakes_the_attached_context() {
        let ctx = egui::Context::default();
        let repainted = repaint_signal(&ctx);
        let (sender, inbox) = channel();

        sender.send(1);
        assert!(repainted.try_recv().is_err(), "nothing attached yet");

        inbox.attach(&ctx);
        std::thread::spawn(move || sender.send(2))
            .join()
            .expect("send");
        repainted.recv_timeout(TIMEOUT).expect("woken");
        assert_eq!(inbox.drain(), vec![1, 2], "earlier events are kept");
    }

    #[test]
    fn sender_clones_without_a_clonable_event() {
        struct NotClone;
        let (sender, inbox) = channel();
        sender.clone().send(NotClone);
        assert_eq!(inbox.drain().len(), 1);
    }

    #[test]
    fn sending_after_the_inbox_is_gone_does_not_wake() {
        let ctx = egui::Context::default();
        let repainted = repaint_signal(&ctx);
        let (sender, inbox) = channel();
        inbox.attach(&ctx);
        drop(inbox);
        sender.send(1);
        assert!(repainted.try_recv().is_err());
    }
}
