use std::cell::{Cell, RefCell};
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

#[derive(Debug)]
pub struct MyBox<T>(T);

impl<T> MyBox<T> {
    pub fn new(value: T) -> Self {
        MyBox(value)
    }

    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T> DerefMut for MyBox<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

pub fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

pub struct Guard {
    name: String,
    drops: Rc<Cell<usize>>,
    log: Rc<RefCell<Vec<String>>>,
}

impl Guard {
    pub fn new(name: &str, drops: Rc<Cell<usize>>, log: Rc<RefCell<Vec<String>>>) -> Guard {
        Guard { name: name.to_string(), drops, log }
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
        self.log.borrow_mut().push(format!("dropped {}", self.name));
    }
}
