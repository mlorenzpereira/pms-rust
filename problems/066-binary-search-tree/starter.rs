#[derive(Debug)]
struct Node {
    val: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

impl Node {
    fn new(val: i32) -> Self {
        Node { val, left: None, right: None }
    }
}

#[derive(Debug, Default)]
pub struct Bst {
    root: Option<Box<Node>>,
}

impl Bst {
    pub fn new() -> Self {
        Bst { root: None }
    }

    pub fn insert(&mut self, val: i32) -> bool {
        todo!()
    }

    pub fn contains(&self, val: i32) -> bool {
        todo!()
    }

    pub fn inorder(&self) -> Vec<i32> {
        todo!()
    }

    pub fn height(&self) -> usize {
        todo!()
    }
}
