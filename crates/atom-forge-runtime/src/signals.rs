//! Signal graph - reactive state management with fine-grained re-rendering

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Debug, Clone)]
pub struct Signal<T> {
    id: SignalId,
    value: Rc<RefCell<T>>,
    subscribers: Rc<RefCell<Vec<SignalId>>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SignalId(u32);

static SIGNAL_COUNTER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

fn next_signal_id() -> SignalId {
    SignalId(SIGNAL_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
}

impl<T: 'static> Signal<T> {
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
            GLOBAL_SIGNAL_GRAPH.with(|graph| {
                graph.mark_dirty(sub_id);
            });
        }
    }
}

impl<T: Clone> Clone for Signal<T> {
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
    dependencies: Rc<RefCell<Vec<SignalId>>>,
    dirty: Rc<RefCell<bool>>,
}

impl<T: Clone + 'static> Computed<T> {
    pub fn new(getter: impl Fn() -> T + 'static) -> Self {
        let id = next_signal_id();
        Self {
            id,
            getter: Box::new(getter),
            value: Rc::new(RefCell::new(None)),
            dependencies: Rc::new(RefCell::new(Vec::new())),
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
        GLOBAL_SIGNAL_GRAPH.with(|graph| {
            graph.mark_dirty(self.id);
        });
    }
}

pub struct Effect {
    id: SignalId,
    callback: Box<dyn FnMut()>,
    cleanup: Option<Box<dyn FnMut()>>,
    tracked_signals: Rc<RefCell<Vec<SignalId>>>,
}

impl Effect {
    pub fn new(callback: impl FnMut() + 'static) -> Self {
        Self {
            id: next_signal_id(),
            callback: Box::new(callback),
            cleanup: None,
            tracked_signals: Rc::new(RefCell::new(Vec::new())),
        }
    }

    pub fn id(&self) -> SignalId {
        self.id
    }

    pub fn run(&mut self) {
        (self.callback)();
    }

    pub fn cleanup(&mut self) {
        if let Some(cleanup) = self.cleanup.take() {
            cleanup();
        }
    }

    pub fn track(&mut self, signal_id: SignalId) {
        self.tracked_signals.borrow_mut().push(signal_id);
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
    fn new() -> Self {
        Self {
            dirty_signals: HashMap::new(),
            effects_to_run: Vec::new(),
        }
    }

    fn mark_dirty(&mut self, id: SignalId) {
        self.dirty_signals.insert(id, true);
        self.effects_to_run.push(id);
    }

    fn run_effects(&mut self) {
        let effects = std::mem::take(&mut self.effects_to_run);
        for _effect_id in effects {
            // Effects would be run here in a real implementation
        }
        self.dirty_signals.clear();
    }
}

use std::sync::Mutex;

struct GlobalSignalGraph;
static GLOBAL_SIGNAL_GRAPH: Mutex<SignalGraph> = Mutex::new(SignalGraph::new());

impl GlobalSignalGraph {
    fn with<F, R>(f: F) -> R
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
    fn test_computed() {
        let count = Signal::new(0);
        let computed = Computed::new(|| count.get() * 2);

        assert_eq!(computed.get(), 0);

        count.set(5);
        assert!(computed.is_dirty());
        assert_eq!(computed.get(), 10);
    }

    #[test]
    fn test_signal_id_uniqueness() {
        let s1: Signal<i32> = Signal::new(1);
        let s2: Signal<i32> = Signal::new(2);
        assert_ne!(s1.id(), s2.id());
    }

    #[test]
    fn test_computed_invalidation() {
        let value = Signal::new(10);
        let computed = Computed::new(|| value.get() * 2);

        assert_eq!(computed.get(), 20);
        assert!(!computed.is_dirty());

        computed.invalidate();
        assert!(computed.is_dirty());
    }
}
