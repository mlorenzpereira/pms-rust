use std::collections::HashMap;

#[derive(Default)]
struct Node {
    children: HashMap<char, Node>,
    is_word: bool,
}

#[derive(Default)]
pub struct Trie {
    root: Node,
}

impl Trie {
    pub fn new() -> Self {
        todo!()
    }

    pub fn insert(&mut self, word: &str) {
        todo!()
    }

    pub fn search(&self, word: &str) -> bool {
        todo!()
    }

    pub fn starts_with(&self, prefix: &str) -> bool {
        todo!()
    }

    pub fn words_with_prefix(&self, prefix: &str) -> Vec<String> {
        todo!()
    }
}
