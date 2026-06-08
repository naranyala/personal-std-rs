use std::cell::RefCell;
use std::rc::Rc;

type Subscriber<T> = Box<dyn Fn(&T)>;

/// A reactive state container that allows multiple subscribers to be notified
/// when the underlying value changes.
pub struct Signal<T> {
    value: Rc<RefCell<T>>,
    subscribers: Rc<RefCell<Vec<Subscriber<T>>>>,
}

impl<T: 'static + Clone> Signal<T> {
    /// Creates a new Signal with the given initial value.
    pub fn new(value: T) -> Self {
        Self {
            value: Rc::new(RefCell::new(value)),
            subscribers: Rc::new(RefCell::new(Vec::new())),
        }
    }

    /// Returns a clone of the current value.
    pub fn get(&self) -> T {
        self.value.borrow().clone()
    }

    /// Updates the value and notifies all subscribers.
    pub fn set(&self, new_value: T) {
        *self.value.borrow_mut() = new_value.clone();
        for subscriber in self.subscribers.borrow().iter() {
            subscriber(&new_value);
        }
    }

    /// Subscribes a callback that will be executed whenever the value changes.
    /// The callback is immediately executed once with the current value.
    pub fn subscribe<F: Fn(&T) + 'static>(&self, callback: F) {
        callback(&self.get());
        self.subscribers.borrow_mut().push(Box::new(callback));
    }
}

impl<T: 'static + Clone> Clone for Signal<T> {
    fn clone(&self) -> Self {
        Self {
            value: self.value.clone(),
            subscribers: self.subscribers.clone(),
        }
    }
}
