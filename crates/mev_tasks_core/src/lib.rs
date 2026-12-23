//! Background jobs and event delivery shared by GUI and native shells.

mod events;
mod invalidation;
mod keyed_worker;
pub mod mailbox;
mod poller;
mod render_gate;
mod spawn;
mod waker;

pub use events::{EventInbox, EventSender, channel};
pub use invalidation::Invalidation;
pub use keyed_worker::KeyedWorker;
pub use poller::Poller;
pub use render_gate::{DEFAULT_WINDOW, GateAction, RenderGate};
pub use spawn::spawn;
pub use waker::Waker;

#[cfg(test)]
mod test_support {
    pub const TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);
}
