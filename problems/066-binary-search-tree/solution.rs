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
        let mut cur = &mut self.root;
        while let Some(node) = cur {
            if val == node.val {
                return false;
            }
            cur = if val < node.val {
                &mut node.left
            } else {
                &mut node.right
            };
        }
        *cur = Some(Box::new(Node::new(val)));
        true
    }

    pub fn contains(&self, val: i32) -> bool {
        let mut cur = &self.root;
        while let Some(node) = cur {
            if val == node.val {
                return true;
            }
            cur = if val < node.val {
                &node.left
            } else {
                &node.right
            };
        }
        false
    }

    pub fn inorder(&self) -> Vec<i32> {
        fn walk(node: &Option<Box<Node>>, out: &mut Vec<i32>) {
            if let Some(n) = node {
                walk(&n.left, out);
                out.push(n.val);
                walk(&n.right, out);
            }
        }
        let mut out = Vec::new();
        walk(&self.root, &mut out);
        out
    }

    pub fn height(&self) -> usize {
        fn h(node: &Option<Box<Node>>) -> usize {
            match node {
                None => 0,
                Some(n) => 1 + h(&n.left).max(h(&n.right)),
            }
        }
        h(&self.root)
    }
}
