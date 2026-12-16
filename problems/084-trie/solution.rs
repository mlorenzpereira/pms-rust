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
        Trie::default()
    }

    pub fn insert(&mut self, word: &str) {
        let mut node = &mut self.root;
        for c in word.chars() {
            node = node.children.entry(c).or_default();
        }
        node.is_word = true;
    }

    fn find(&self, prefix: &str) -> Option<&Node> {
        let mut node = &self.root;
        for c in prefix.chars() {
            node = node.children.get(&c)?;
        }
        Some(node)
    }

    pub fn search(&self, word: &str) -> bool {
        self.find(word).is_some_and(|n| n.is_word)
    }

    pub fn starts_with(&self, prefix: &str) -> bool {
        self.find(prefix).is_some()
    }

    pub fn words_with_prefix(&self, prefix: &str) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(node) = self.find(prefix) {
            let mut buf = prefix.to_string();
            collect(node, &mut buf, &mut out);
        }
        out.sort();
        out
    }
}

fn collect(node: &Node, buf: &mut String, out: &mut Vec<String>) {
    if node.is_word {
        out.push(buf.clone());
    }
    for (&c, child) in &node.children {
        buf.push(c);
        collect(child, buf, out);
        buf.pop();
    }
}
