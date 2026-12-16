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
        EventBus { handlers: HashMap::new(), next_id: 0 }
    }

    pub fn subscribe<F>(&mut self, topic: &str, handler: F) -> usize
    where
        F: Fn(&Event) + 'static,
    {
        let id = self.next_id;
        self.next_id += 1;
        let boxed: Box<dyn Fn(&Event)> = Box::new(handler);
        self.handlers
            .entry(topic.to_string())
            .or_default()
            .push((id, boxed));
        id
    }

    pub fn unsubscribe(&mut self, id: usize) -> bool {
        for list in self.handlers.values_mut() {
            if let Some(pos) = list.iter().position(|(i, _)| *i == id) {
                list.remove(pos);
                return true;
            }
        }
        false
    }

    pub fn emit(&self, event: &Event) -> usize {
        match self.handlers.get(&event.topic) {
            None => 0,
            Some(list) => {
                for (_, h) in list {
                    h(event);
                }
                list.len()
            }
        }
    }

    pub fn subscriber_count(&self, topic: &str) -> usize {
        self.handlers.get(topic).map_or(0, |list| list.len())
    }
}
