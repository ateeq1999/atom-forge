//! Signal graph - reactive state management with fine-grained re-rendering

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};

static SIGNAL_COUNTER: AtomicU32 = AtomicU32::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SignalId(u32);

fn next_signal_id() -> SignalId {
    SignalId(SIGNAL_COUNTER.fetch_add(1, Ordering::Relaxed))
}

#[derive(Debug)]
pub struct Signal<T> {
    id: SignalId,
    value: Rc<RefCell<T>>,
    subscribers: Rc<RefCell<Vec<SignalId>>>,
}

impl<T> Signal<T> {
    pub fn new(value: T) -> Self {
        Self {
            id: next_signal_id(),
            value: Rc::new(RefCell::new(value)),
            subscribers: Rc::new(RefCell::new(Vec::new())),
        }
    }

    pub fn id(&self) -> SignalId {
        self.id
    }

    pub fn get(&self) -> T
    where
        T: Clone,
    {
        self.value.borrow().clone()
    }

    pub fn set(&self, value: T) {
        *self.value.borrow_mut() = value;
        self.notify();
    }

    pub fn update<F>(&self, f: F)
    where
        F: FnOnce(&mut T),
    {
        f(&mut self.value.borrow_mut());
        self.notify();
    }

    pub fn subscribe(&self, subscriber: SignalId) {
        self.subscribers.borrow_mut().push(subscriber);
    }

    fn notify(&self) {
        let subs: Vec<SignalId> = self.subscribers.borrow().clone();
        for sub_id in subs {
            if let Ok(mut graph) = GLOBAL_SIGNAL_GRAPH.lock() {
                graph.mark_dirty(sub_id);
            }
        }
    }
}

impl<T> Clone for Signal<T> {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            value: Rc::clone(&self.value),
            subscribers: Rc::new(RefCell::new(Vec::new())),
        }
    }
}

pub struct Computed<T> {
    id: SignalId,
    getter: Box<dyn Fn() -> T>,
    value: Rc<RefCell<Option<T>>>,
    dirty: Rc<RefCell<bool>>,
}

impl<T: Clone + 'static> Computed<T> {
    pub fn new(getter: impl Fn() -> T + 'static) -> Self {
        Self {
            id: next_signal_id(),
            getter: Box::new(getter),
            value: Rc::new(RefCell::new(None)),
            dirty: Rc::new(RefCell::new(true)),
        }
    }

    pub fn id(&self) -> SignalId {
        self.id
    }

    pub fn get(&self) -> T {
        if *self.dirty.borrow() {
            *self.value.borrow_mut() = Some((self.getter)());
            *self.dirty.borrow_mut() = false;
        }
        self.value.borrow().as_ref().unwrap().clone()
    }

    pub fn is_dirty(&self) -> bool {
        *self.dirty.borrow()
    }

    pub fn invalidate(&self) {
        *self.dirty.borrow_mut() = true;
    }
}

pub struct Effect {
    id: SignalId,
    callback: Box<dyn FnMut()>,
    cleanup: Option<Box<dyn FnMut()>>,
}

impl Effect {
    pub fn new(callback: impl FnMut() + 'static) -> Self {
        Self {
            id: next_signal_id(),
            callback: Box::new(callback),
            cleanup: None,
        }
    }

    pub fn id(&self) -> SignalId {
        self.id
    }

    pub fn run(&mut self) {
        (self.callback)();
    }

    pub fn cleanup(&mut self) {
        if let Some(mut cleanup) = self.cleanup.take() {
            cleanup();
        }
    }
}

thread_local! {
    static CURRENT_TRACKER: RefCell<Option<SignalId>> = RefCell::new(None);
}

pub struct SignalGraph {
    dirty_signals: HashMap<SignalId, bool>,
    effects_to_run: Vec<SignalId>,
}

impl SignalGraph {
    pub fn new() -> Self {
        Self {
            dirty_signals: HashMap::new(),
            effects_to_run: Vec::new(),
        }
    }

    pub fn mark_dirty(&mut self, id: SignalId) {
        self.dirty_signals.insert(id, true);
        self.effects_to_run.push(id);
    }

    pub fn run_effects(&mut self) {
        let effects = std::mem::take(&mut self.effects_to_run);
        for _effect_id in effects {}
        self.dirty_signals.clear();
    }
}

use std::sync::LazyLock;
use std::sync::Mutex;

struct GlobalSignalGraph;
static GLOBAL_SIGNAL_GRAPH: LazyLock<Mutex<SignalGraph>> =
    LazyLock::new(|| Mutex::new(SignalGraph::new()));

impl GlobalSignalGraph {
    pub fn with<F, R>(f: F) -> R
    where
        F: FnOnce(&mut SignalGraph) -> R,
    {
        let mut guard = GLOBAL_SIGNAL_GRAPH.lock().unwrap();
        f(&mut guard)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_signal() {
        let signal = Signal::new(5);
        assert_eq!(signal.get(), 5);

        signal.set(10);
        assert_eq!(signal.get(), 10);
    }

    #[test]
    fn test_signal_id_uniqueness() {
        let s1: Signal<i32> = Signal::new(1);
        let s2: Signal<i32> = Signal::new(2);
        assert_ne!(s1.id(), s2.id());
    }

    #[test]
    fn test_computed() {
        let computed = Computed::new(|| 5 * 2);

        assert_eq!(computed.get(), 10);
        assert!(!computed.is_dirty());

        computed.invalidate();
        assert!(computed.is_dirty());
        assert_eq!(computed.get(), 10);
    }

    #[test]
    fn test_computed_invalidation() {
        let value = Signal::new(10);
        let value_clone = value.clone();
        let computed = Computed::new(move || value_clone.get() * 2);

        assert_eq!(computed.get(), 20);
        assert!(!computed.is_dirty());

        computed.invalidate();
        assert!(computed.is_dirty());
    }
}
