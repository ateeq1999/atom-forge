//! Signal graph - reactive state management

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Mutex;

pub struct Signal<T> {
    value: Rc<RefCell<T>>,
    subscribers: Rc<RefCell<Vec<Rc<RefCell<dyn Fn()>>>>>,
}

impl<T: 'static> Signal<T> {
    pub fn new(value: T) -> Self {
        Self {
            value: Rc::new(RefCell::new(value)),
            subscribers: Rc::new(RefCell::new(Vec::new())),
        }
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

    pub fn subscribe<F: Fn() + 'static>(&self, callback: F) {
        self.subscribers
            .borrow_mut()
            .push(Rc::new(RefCell::new(callback)));
    }

    fn notify(&self) {
        for subscriber in self.subscribers.borrow().iter() {
            (subscriber.borrow())();
        }
    }
}

impl<T: Clone> Clone for Signal<T> {
    fn clone(&self) -> Self {
        Self {
            value: Rc::clone(&self.value),
            subscribers: Rc::new(RefCell::new(Vec::new())),
        }
    }
}

pub struct Computed<T> {
    getter: Box<dyn Fn() -> T>,
    value: Rc<RefCell<Option<T>>>,
    dependencies: Vec<Signal<dyn std::any::Any>>,
}

impl<T: Clone + 'static> Computed<T> {
    pub fn new(getter: impl Fn() -> T + 'static) -> Self {
        Self {
            getter: Box::new(getter),
            value: Rc::new(RefCell::new(None)),
            dependencies: Vec::new(),
        }
    }

    pub fn get(&self) -> T {
        if self.value.borrow().is_none() {
            *self.value.borrow_mut() = Some((self.getter)());
        }
        self.value.borrow().as_ref().unwrap().clone()
    }

    pub fn invalidate(&self) {
        *self.value.borrow_mut() = None;
    }
}

pub struct Effect {
    callback: Box<dyn FnMut()>,
    cleanup: Option<Box<dyn FnMut()>>,
}

impl Effect {
    pub fn new(callback: impl FnMut() + 'static) -> Self {
        Self {
            callback: Box::new(callback),
            cleanup: None,
        }
    }

    pub fn run(&mut self) {
        (self.callback)();
    }

    pub fn cleanup(&mut self) {
        if let Some(cleanup) = self.cleanup.take() {
            cleanup();
        }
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
        assert_eq!(computed.get(), 10);
    }
}
