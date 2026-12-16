use std::cell::{Cell, RefCell};
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

#[derive(Debug)]
pub struct MyBox<T>(T);

impl<T> MyBox<T> {
    pub fn new(value: T) -> Self {
        todo!()
    }

    pub fn into_inner(self) -> T {
        todo!()
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        todo!()
    }
}

impl<T> DerefMut for MyBox<T> {
    fn deref_mut(&mut self) -> &mut T {
        todo!()
    }
}

pub fn greet(name: &str) -> String {
    todo!()
}

pub struct Guard {
    name: String,
    drops: Rc<Cell<usize>>,
    log: Rc<RefCell<Vec<String>>>,
}

impl Guard {
    pub fn new(name: &str, drops: Rc<Cell<usize>>, log: Rc<RefCell<Vec<String>>>) -> Guard {
        todo!()
    }
}

impl Drop for Guard {
    fn drop(&mut self) {}
}
