#[derive(Debug)]
struct Node {
    val: i32,
    next: Option<Box<Node>>,
}

#[derive(Debug)]
pub struct List {
    head: Option<Box<Node>>,
}

impl List {
    pub fn new() -> List {
        List { head: None }
    }

    pub fn push(&mut self, val: i32) {
        todo!()
    }

    pub fn pop(&mut self) -> Option<i32> {
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }

    pub fn reverse(&mut self) {
        todo!()
    }

    pub fn to_vec(&self) -> Vec<i32> {
        todo!()
    }
}
