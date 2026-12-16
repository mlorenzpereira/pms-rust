use std::collections::{HashMap, VecDeque};

pub struct LruCache {
    capacity: usize,
    map: HashMap<i32, i32>,
    // Front = least recently used, back = most recently used.
    order: VecDeque<i32>,
}

impl LruCache {
    pub fn new(capacity: usize) -> Self {
        todo!()
    }

    pub fn get(&mut self, key: i32) -> Option<i32> {
        todo!()
    }

    pub fn put(&mut self, key: i32, value: i32) {
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }
}
