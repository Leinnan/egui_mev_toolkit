//! Crux FFI bridge combining typed in-process event injection with
//! panic-safe core recovery for native shells (Swift / Kotlin via BoltFFI).
//!
//! - [`CoreBridge`] keeps the serialized bincode API used by shells while
//!   exposing [`CoreBridge::process_event`] so background Rust tasks can send
//!   typed events without a serde round-trip (preserving `#[serde(skip)]`
//!   internal variants). Notification effects (`ResolveSerialized::Never`) are
//!   never retained in the pending registry.
//! - [`GuardedBridge`] wraps [`CoreBridge`] in a poison-safe `Mutex` and
//!   catches unwinding panics so a panic never crosses `extern "C"`. On panic,
//!   the core is replaced via the caller's factory and [`GuardedBridge::take_reset`]
//!   reports the reset once to the shell.

use std::any::Any;
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crux_core::bridge::{
    BincodeFfiFormat, BridgeError, EffectId, FfiFormat, Request, ResolveSerialized,
};
use crux_core::{App, Core, EffectFFI, Resolvable, ResolveError};
use serde::{Deserialize, Serialize};

/// Failure modes returned by [`CoreBridge`].
#[derive(Debug, thiserror::Error)]
pub enum CoreBridgeError {
    /// The shell sent bytes that could not be decoded as `A::Event`.
    #[error("could not deserialize event: {0}")]
    DeserializeEvent(#[source] bincode::Error),
    /// The shell resolved an effect id that is not currently pending.
    #[error("no pending effect with id {0}")]
    UnknownEffect(u32),
    /// The shell resolved a notification effect that expects no response.
    #[error("effect {0} does not expect a response")]
    NotResolvable(u32),
    /// The response bytes did not match the effect's output type or failed to resolve.
    #[error("could not resolve effect {id}: {source}")]
    Resolve {
        /// Effect id the shell tried to resolve.
        id: u32,
        /// Underlying deserialization or resolution error.
        #[source]
        source: BridgeError<BincodeFfiFormat>,
    },
    /// Follow-up processing inside the core failed.
    #[error("could not process effects: {0}")]
    Process(#[from] ResolveError),
    /// The effect requests could not be serialized for the shell.
    #[error("could not serialize effect requests: {0}")]
    SerializeRequests(#[source] bincode::Error),
    /// The view model could not be serialized for the shell.
    #[error("could not serialize view model: {0}")]
    SerializeView(#[source] bincode::Error),
}

struct Registry {
    entries: HashMap<u32, ResolveSerialized<BincodeFfiFormat>>,
    next_id: u32,
}

impl Registry {
    fn issue_id(&mut self) -> u32 {
        loop {
            let id = self.next_id;
            self.next_id = self.next_id.wrapping_add(1);
            if !self.entries.contains_key(&id) {
                return id;
            }
        }
    }
}

/// No-op resolvable used to drive `Core::resolve` after the registry callback
/// already resolved the underlying request.
struct AlreadyResolved;

impl Resolvable<()> for AlreadyResolved {
    fn resolve(&mut self, (): ()) -> Result<(), ResolveError> {
        Ok(())
    }
}

/// Crux bridge accepting both serialized shell events and typed in-process events.
pub struct CoreBridge<A: App> {
    core: Core<A>,
    registry: Mutex<Registry>,
}

impl<A> CoreBridge<A>
where
    A: App,
    A::Effect: EffectFFI,
{
    /// Wrap a Crux [`Core`].
    #[must_use]
    pub fn new(core: Core<A>) -> Self {
        Self {
            core,
            registry: Mutex::new(Registry {
                entries: HashMap::new(),
                next_id: 0,
            }),
        }
    }

    /// Process a bincode-serialized event from the shell and write serialized
    /// effect requests into `requests_out`.
    pub fn update<'a>(
        &self,
        event: &'a [u8],
        requests_out: &mut Vec<u8>,
    ) -> Result<(), CoreBridgeError>
    where
        A::Event: Deserialize<'a>,
    {
        let event =
            BincodeFfiFormat::deserialize(event).map_err(CoreBridgeError::DeserializeEvent)?;
        self.process_event(event, requests_out)
    }

    /// Process a typed event from Rust without a bincode round-trip.
    pub fn process_event(
        &self,
        event: A::Event,
        requests_out: &mut Vec<u8>,
    ) -> Result<(), CoreBridgeError> {
        let effects = self.core.process_event(event);
        self.serialize_effects(effects, requests_out)
    }

    /// Resolve a pending effect with bincode-serialized output and write any
    /// follow-up effect requests into `requests_out`.
    pub fn resolve(
        &self,
        id: EffectId,
        output: &[u8],
        requests_out: &mut Vec<u8>,
    ) -> Result<(), CoreBridgeError> {
        self.resume(id.0, output)?;
        let effects = self.core.resolve(&mut AlreadyResolved, ())?;
        self.serialize_effects(effects, requests_out)
    }

    /// Serialize the current view model into `view_out`.
    pub fn view(&self, view_out: &mut Vec<u8>) -> Result<(), CoreBridgeError>
    where
        A::ViewModel: Serialize,
    {
        BincodeFfiFormat::serialize(view_out, &self.core.view())
            .map_err(CoreBridgeError::SerializeView)
    }

    /// Number of effects currently awaiting a shell response.
    #[must_use]
    pub fn pending_effects(&self) -> usize {
        self.lock_registry().entries.len()
    }

    fn resume(&self, id: u32, output: &[u8]) -> Result<(), CoreBridgeError> {
        let entry = self
            .lock_registry()
            .entries
            .remove(&id)
            .ok_or(CoreBridgeError::UnknownEffect(id))?;
        let result = match entry {
            ResolveSerialized::Never => return Err(CoreBridgeError::NotResolvable(id)),
            ResolveSerialized::Once(resolve) => resolve(output),
            ResolveSerialized::Many(mut resolve) => {
                let result = resolve(output);
                self.lock_registry()
                    .entries
                    .insert(id, ResolveSerialized::Many(resolve));
                result
            }
        };
        result.map_err(|source| CoreBridgeError::Resolve { id, source })
    }

    fn lock_registry(&self) -> MutexGuard<'_, Registry> {
        self.registry.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn serialize_effects(
        &self,
        effects: Vec<A::Effect>,
        requests_out: &mut Vec<u8>,
    ) -> Result<(), CoreBridgeError> {
        let requests: Vec<_> = {
            let mut registry = self.lock_registry();
            effects
                .into_iter()
                .map(|effect| {
                    let (effect, resolve) = effect.serialize::<BincodeFfiFormat>();
                    let id = registry.issue_id();
                    if !matches!(resolve, ResolveSerialized::Never) {
                        registry.entries.insert(id, resolve);
                    }
                    Request {
                        id: EffectId(id),
                        effect,
                    }
                })
                .collect()
        };
        BincodeFfiFormat::serialize(requests_out, &requests)
            .map_err(CoreBridgeError::SerializeRequests)
    }
}

/// An empty bincode-encoded list of effect requests, as native shells decode it.
#[must_use]
pub fn empty_requests() -> Vec<u8> {
    let mut out = Vec::new();
    match BincodeFfiFormat::serialize(&mut out, &Vec::<u8>::new()) {
        Ok(()) => out,
        Err(error) => panic!("failed to encode empty request list: {error}"),
    }
}

/// Extract a human-readable message from a caught panic payload.
#[must_use]
pub fn panic_message(payload: &(dyn Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".to_owned())
}

type CoreFactory<A> = Box<dyn Fn() -> Core<A> + Send + Sync>;
type ErrorSink = Box<dyn Fn(&str) + Send + Sync>;

/// Panic-catching, poison-safe wrapper around [`CoreBridge`] for FFI shells.
///
/// Every entry point catches unwinding panics so they never cross `extern "C"`.
/// When a panic occurs, the core is rebuilt via the supplied factory and
/// [`GuardedBridge::take_reset`] returns `true` once so the shell can discard
/// cached delta state and re-send launch events.
pub struct GuardedBridge<A: App> {
    core: Mutex<CoreBridge<A>>,
    reset: AtomicBool,
    factory: CoreFactory<A>,
    on_error: Option<ErrorSink>,
    ignore_stale_effects: bool,
}

impl<A> GuardedBridge<A>
where
    A: App + Default + 'static,
    A::Model: Default,
    A::Effect: EffectFFI,
{
    /// Create a guarded bridge that rebuilds `Core::new()` after a panic.
    #[must_use]
    pub fn new() -> Self {
        Self::with_factory(Core::new)
    }
}

impl<A> Default for GuardedBridge<A>
where
    A: App + Default + 'static,
    A::Model: Default,
    A::Effect: EffectFFI,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<A> GuardedBridge<A>
where
    A: App,
    A::Effect: EffectFFI,
{
    /// Create a guarded bridge with a custom core factory.
    #[must_use]
    pub fn with_factory(factory: impl Fn() -> Core<A> + Send + Sync + 'static) -> Self {
        let initial = CoreBridge::new(factory());
        Self {
            core: Mutex::new(initial),
            reset: AtomicBool::new(false),
            factory: Box::new(factory),
            on_error: None,
            ignore_stale_effects: true,
        }
    }

    /// Install a callback invoked for bridge errors and recovered panics.
    #[must_use]
    pub fn with_error_logger(mut self, logger: impl Fn(&str) + Send + Sync + 'static) -> Self {
        self.on_error = Some(Box::new(logger));
        self
    }

    /// Configure whether resolving an unknown/expired effect ID silently
    /// returns an empty request list instead of logging an error.
    #[must_use]
    pub fn with_ignore_stale_effects(mut self, ignore: bool) -> Self {
        self.ignore_stale_effects = ignore;
        self
    }

    /// Send a bincode-serialized event; returns bincode-serialized effect requests.
    #[must_use]
    pub fn update(&self, data: &[u8]) -> Vec<u8>
    where
        for<'de> A::Event: Deserialize<'de>,
    {
        self.guarded("update", |core| {
            let mut effects = Vec::new();
            core.update(data, &mut effects).map(|()| effects)
        })
    }

    /// Send a typed in-process event; returns bincode-serialized effect requests.
    #[must_use]
    pub fn process_event(&self, event: A::Event) -> Vec<u8> {
        self.guarded("process_event", |core| {
            let mut effects = Vec::new();
            core.process_event(event, &mut effects).map(|()| effects)
        })
    }

    /// Resolve effect `id` with bincode-serialized output; returns new effect requests.
    #[must_use]
    pub fn resolve(&self, id: u32, data: &[u8]) -> Vec<u8> {
        self.guarded("resolve", |core| {
            let mut effects = Vec::new();
            match core.resolve(EffectId(id), data, &mut effects) {
                Ok(()) => Ok(effects),
                Err(CoreBridgeError::UnknownEffect(_) | CoreBridgeError::NotResolvable(_))
                    if self.ignore_stale_effects =>
                {
                    Ok(empty_requests())
                }
                Err(CoreBridgeError::Resolve {
                    source: BridgeError::ProcessResponse(_),
                    ..
                }) if self.ignore_stale_effects => Ok(empty_requests()),
                Err(error) => Err(error),
            }
        })
    }

    /// Serialize the current view model. If the core panicked while building
    /// the view, it is replaced and the fresh core's initial view is returned.
    #[must_use]
    pub fn view(&self) -> Vec<u8>
    where
        A::ViewModel: Serialize,
    {
        let read = |core: &CoreBridge<A>| {
            let mut out = Vec::new();
            core.view(&mut out).map(|()| out)
        };
        if let Some(view) = self.call("view", read) {
            return view;
        }
        match catch_unwind(AssertUnwindSafe(|| read(&self.lock()))) {
            Ok(Ok(view)) => view,
            Ok(Err(error)) => {
                self.report(&format!("crux bridge: fresh core view failed: {error}"));
                Vec::new()
            }
            Err(payload) => {
                let message = panic_message(payload.as_ref());
                self.report(&format!(
                    "crux bridge: fresh core view panicked ({message})"
                ));
                Vec::new()
            }
        }
    }

    /// Returns `true` once if the core was replaced after a panic since the last call.
    #[must_use]
    pub fn take_reset(&self) -> bool {
        self.reset.swap(false, Ordering::AcqRel)
    }

    /// Number of pending resolvable effects.
    #[must_use]
    pub fn pending_effects(&self) -> usize {
        self.lock().pending_effects()
    }

    fn lock(&self) -> MutexGuard<'_, CoreBridge<A>> {
        self.core.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn report(&self, message: &str) {
        if let Some(logger) = &self.on_error {
            logger(message);
        }
    }

    fn guarded(
        &self,
        what: &str,
        body: impl FnOnce(&CoreBridge<A>) -> Result<Vec<u8>, CoreBridgeError>,
    ) -> Vec<u8> {
        self.call(what, body).unwrap_or_else(empty_requests)
    }

    fn call(
        &self,
        what: &str,
        body: impl FnOnce(&CoreBridge<A>) -> Result<Vec<u8>, CoreBridgeError>,
    ) -> Option<Vec<u8>> {
        let mut core = self.lock();
        match catch_unwind(AssertUnwindSafe(|| body(&core))) {
            Ok(Ok(out)) => Some(out),
            Ok(Err(error)) => {
                self.report(&format!("crux bridge: {what} failed: {error}"));
                None
            }
            Err(payload) => {
                let message = panic_message(payload.as_ref());
                self.report(&format!(
                    "crux bridge: {what} panicked ({message}); starting a new core"
                ));
                *core = CoreBridge::new((self.factory)());
                self.reset.store(true, Ordering::Release);
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex as StdMutex};

    use crux_core::Command;
    use crux_core::Effect;
    use crux_core::capability::Operation;
    use crux_core::render::{RenderOperation, render};
    use serde::{Deserialize, Serialize};

    use super::*;

    #[derive(Debug, Default)]
    struct TestModel {
        count: i32,
        last_internal: Option<String>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    enum TestEvent {
        Increment,
        Panic,
        AskShell,
        ShellAnswered(i32),
        #[serde(skip)]
        Internal(String),
    }

    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    struct AskOp;

    impl Operation for AskOp {
        type Output = i32;
    }

    enum TestEffect {
        Render(crux_core::Request<RenderOperation>),
        Ask(crux_core::Request<AskOp>),
    }

    impl From<crux_core::Request<RenderOperation>> for TestEffect {
        fn from(req: crux_core::Request<RenderOperation>) -> Self {
            Self::Render(req)
        }
    }

    impl From<crux_core::Request<AskOp>> for TestEffect {
        fn from(req: crux_core::Request<AskOp>) -> Self {
            Self::Ask(req)
        }
    }

    impl Effect for TestEffect {}

    impl EffectFFI for TestEffect {
        type Ffi = TestEffectFfi;

        fn serialize<F: FfiFormat>(self) -> (Self::Ffi, ResolveSerialized<F>) {
            match self {
                Self::Render(req) => req.serialize(TestEffectFfi::Render),
                Self::Ask(req) => req.serialize(TestEffectFfi::Ask),
            }
        }
    }

    #[derive(Debug, Serialize, Deserialize)]
    enum TestEffectFfi {
        Render(RenderOperation),
        Ask(AskOp),
    }

    #[derive(Default)]
    struct TestApp;

    #[derive(Debug, Serialize, Deserialize, PartialEq)]
    struct TestView {
        count: i32,
        last_internal: Option<String>,
    }

    impl App for TestApp {
        type Event = TestEvent;
        type Model = TestModel;
        type ViewModel = TestView;
        type Effect = TestEffect;

        fn update(
            &self,
            event: Self::Event,
            model: &mut Self::Model,
        ) -> Command<Self::Effect, Self::Event> {
            match event {
                TestEvent::Increment => {
                    model.count += 1;
                    render::<TestEffect, TestEvent>()
                }
                TestEvent::Panic => panic!("boom"),
                TestEvent::AskShell => {
                    Command::request_from_shell(AskOp).then_send(TestEvent::ShellAnswered)
                }
                TestEvent::ShellAnswered(value) => {
                    model.count += value;
                    render::<TestEffect, TestEvent>()
                }
                TestEvent::Internal(note) => {
                    model.last_internal = Some(note);
                    render::<TestEffect, TestEvent>()
                }
            }
        }

        fn view(&self, model: &Self::Model) -> Self::ViewModel {
            TestView {
                count: model.count,
                last_internal: model.last_internal.clone(),
            }
        }
    }

    fn decode_requests(bytes: &[u8]) -> Vec<Request<TestEffectFfi>> {
        BincodeFfiFormat::deserialize(bytes).expect("requests decode")
    }

    fn decode_view(bytes: &[u8]) -> TestView {
        BincodeFfiFormat::deserialize(bytes).expect("view decodes")
    }

    #[test]
    fn typed_internal_events_and_registry_cleanup_work() {
        let bridge = CoreBridge::<TestApp>::new(Core::new());
        let mut out = Vec::new();
        bridge
            .process_event(TestEvent::Internal("direct".into()), &mut out)
            .unwrap();
        assert_eq!(bridge.pending_effects(), 0, "render is never retained");

        let mut view_bytes = Vec::new();
        bridge.view(&mut view_bytes).unwrap();
        assert_eq!(
            decode_view(&view_bytes).last_internal.as_deref(),
            Some("direct")
        );

        let mut ask_out = Vec::new();
        bridge
            .process_event(TestEvent::AskShell, &mut ask_out)
            .unwrap();
        assert_eq!(bridge.pending_effects(), 1);
        let req = decode_requests(&ask_out).pop().unwrap();

        let mut answer = Vec::new();
        BincodeFfiFormat::serialize(&mut answer, &42i32).unwrap();
        let mut follow_up = Vec::new();
        bridge.resolve(req.id, &answer, &mut follow_up).unwrap();
        assert_eq!(bridge.pending_effects(), 0);

        view_bytes.clear();
        bridge.view(&mut view_bytes).unwrap();
        assert_eq!(decode_view(&view_bytes).count, 42);
    }

    #[test]
    fn guarded_bridge_recovers_from_panic_and_ignores_stale_effects() {
        let logs = Arc::new(StdMutex::new(Vec::<String>::new()));
        let sink = logs.clone();
        let bridge = GuardedBridge::<TestApp>::new()
            .with_error_logger(move |msg| sink.lock().unwrap().push(msg.to_owned()));

        let mut inc = Vec::new();
        BincodeFfiFormat::serialize(&mut inc, &TestEvent::Increment).unwrap();
        let _ = bridge.update(&inc);
        assert_eq!(decode_view(&bridge.view()).count, 1);

        let mut stale_answer = Vec::new();
        BincodeFfiFormat::serialize(&mut stale_answer, &7i32).unwrap();
        let stale_effects = bridge.resolve(999, &stale_answer);
        let empty: Vec<u64> = BincodeFfiFormat::deserialize(&stale_effects).unwrap();
        assert!(empty.is_empty());

        let mut boom = Vec::new();
        BincodeFfiFormat::serialize(&mut boom, &TestEvent::Panic).unwrap();
        let after_panic = bridge.update(&boom);
        let empty: Vec<u64> = BincodeFfiFormat::deserialize(&after_panic).unwrap();
        assert!(empty.is_empty());
        assert!(bridge.take_reset());
        assert!(!bridge.take_reset());
        assert_eq!(decode_view(&bridge.view()).count, 0);
        assert!(logs.lock().unwrap().iter().any(|m| m.contains("boom")));
    }

    #[test]
    fn malformed_event_does_not_reset_core() {
        let bridge = GuardedBridge::<TestApp>::new();
        let effects = bridge.update(&[0xff, 0xff, 0xff, 0xff]);
        let empty: Vec<u64> = BincodeFfiFormat::deserialize(&effects).unwrap();
        assert!(empty.is_empty());
        assert!(!bridge.take_reset());
    }
}
