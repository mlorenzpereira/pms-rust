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
        let next = self.head.take();
        self.head = Some(Box::new(Node { val, next }));
    }

    pub fn pop(&mut self) -> Option<i32> {
        match self.head.take() {
            Some(node) => {
                self.head = node.next;
                Some(node.val)
            }
            None => None,
        }
    }

    pub fn len(&self) -> usize {
        let mut n = 0;
        let mut cur = &self.head;
        while let Some(node) = cur {
            n += 1;
            cur = &node.next;
        }
        n
    }

    pub fn is_empty(&self) -> bool {
        self.head.is_none()
    }

    pub fn reverse(&mut self) {
        let mut prev: Option<Box<Node>> = None;
        let mut cur = self.head.take();
        while let Some(mut node) = cur {
            cur = node.next.take();
            node.next = prev;
            prev = Some(node);
        }
        self.head = prev;
    }

    pub fn to_vec(&self) -> Vec<i32> {
        fn collect(node: &Option<Box<Node>>, out: &mut Vec<i32>) {
            if let Some(n) = node {
                out.push(n.val);
                collect(&n.next, out);
            }
        }
        let mut out = Vec::new();
        collect(&self.head, &mut out);
        out
    }
}
