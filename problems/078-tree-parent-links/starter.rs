use std::cell::RefCell;
use std::rc::{Rc, Weak};

pub struct TreeNode {
    pub name: String,
    pub parent: Weak<RefCell<TreeNode>>,
    pub children: Vec<NodeRef>,
}

pub type NodeRef = Rc<RefCell<TreeNode>>;

pub fn new_node(name: &str) -> NodeRef {
    todo!()
}

pub fn add_child(parent: &NodeRef, child: &NodeRef) {
    todo!()
}

pub fn parent_of(node: &NodeRef) -> Option<NodeRef> {
    todo!()
}

pub fn depth(node: &NodeRef) -> usize {
    todo!()
}

pub fn path_to_root(node: &NodeRef) -> Vec<String> {
    todo!()
}
