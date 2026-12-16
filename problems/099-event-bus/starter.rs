use std::collections::HashMap;

pub struct Event {
    pub topic: String,
    pub payload: String,
}

pub struct EventBus {
    handlers: HashMap<String, Vec<(usize, Box<dyn Fn(&Event)>)>>,
    next_id: usize,
}

impl EventBus {
    pub fn new() -> EventBus {
        todo!()
    }

    pub fn subscribe<F>(&mut self, topic: &str, handler: F) -> usize
    where
        F: Fn(&Event) + 'static,
    {
        todo!()
    }

    pub fn unsubscribe(&mut self, id: usize) -> bool {
        todo!()
    }

    pub fn emit(&self, event: &Event) -> usize {
        todo!()
    }

    pub fn subscriber_count(&self, topic: &str) -> usize {
        todo!()
    }
}
