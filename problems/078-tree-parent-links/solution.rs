use std::cell::RefCell;
use std::rc::{Rc, Weak};

pub struct TreeNode {
    pub name: String,
    pub parent: Weak<RefCell<TreeNode>>,
    pub children: Vec<NodeRef>,
}

pub type NodeRef = Rc<RefCell<TreeNode>>;

pub fn new_node(name: &str) -> NodeRef {
    Rc::new(RefCell::new(TreeNode {
        name: name.to_string(),
        parent: Weak::new(),
        children: Vec::new(),
    }))
}

pub fn add_child(parent: &NodeRef, child: &NodeRef) {
    child.borrow_mut().parent = Rc::downgrade(parent);
    parent.borrow_mut().children.push(Rc::clone(child));
}

pub fn parent_of(node: &NodeRef) -> Option<NodeRef> {
    let parent = node.borrow().parent.upgrade();
    parent
}

pub fn depth(node: &NodeRef) -> usize {
    let mut d = 0;
    let mut current = parent_of(node);
    while let Some(p) = current {
        d += 1;
        current = parent_of(&p);
    }
    d
}

pub fn path_to_root(node: &NodeRef) -> Vec<String> {
    let mut path = vec![node.borrow().name.clone()];
    let mut current = parent_of(node);
    while let Some(p) = current {
        path.push(p.borrow().name.clone());
        current = parent_of(&p);
    }
    path
}
