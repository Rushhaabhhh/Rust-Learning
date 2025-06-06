//! Single-threaded reference counting with `Rc<T>` and cycle prevention via `Weak<T>`.
//!
//! Mental Model:
//! - `Rc<T>` keeps two counts on the heap: `strong_count` and `weak_count`.
//! - The inner `T` is dropped as soon as `strong_count == 0` (even if `weak_count > 0`).
//! - In parent <-> child trees, parents hold strong `Rc<Child>` links downward, while
//!   children hold non-owning `Weak<Parent>` links upward, so back-references do not keep parents alive.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
pub struct TreeNode {
    pub name: String,
    parent: RefCell<Weak<TreeNode>>,
    children: RefCell<Vec<Rc<TreeNode>>>,
}

impl TreeNode {
    pub fn new(name: impl Into<String>) -> Rc<Self> {
        Rc::new(Self {
            name: name.into(),
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        })
    }

    pub fn add_child(parent: &Rc<TreeNode>, child: Rc<TreeNode>) -> Result<(), &'static str> {
        if child.parent.borrow().upgrade().is_some() {
            return Err("child already has a parent");
        }
        let mut ancestor = Some(Rc::clone(parent));
        while let Some(node) = ancestor {
            if Rc::ptr_eq(&node, &child) {
                return Err("link would create an ownership cycle");
            }
            ancestor = node.parent.borrow().upgrade();
        }
        *child.parent.borrow_mut() = Rc::downgrade(parent);
        parent.children.borrow_mut().push(child);
        Ok(())
    }

    pub fn parent_name(&self) -> Option<String> {
        self.parent.borrow().upgrade().map(|p| p.name.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_cycles_and_duplicate_parentage() {
        let root = TreeNode::new("root");
        let child = TreeNode::new("child");
        assert!(TreeNode::add_child(&root, Rc::clone(&root)).is_err());
        TreeNode::add_child(&root, Rc::clone(&child)).unwrap();
        assert!(TreeNode::add_child(&child, Rc::clone(&root)).is_err());
        assert!(TreeNode::add_child(&root, Rc::clone(&child)).is_err());
        assert_eq!(Rc::strong_count(&root), 1);
    }

    #[test]
    fn weak_parent_pointers_prevent_reference_cycles_and_drop_cleanly() {
        let child = TreeNode::new("leaf");
        assert_eq!(child.parent_name(), None);

        {
            let root = TreeNode::new("root");
            TreeNode::add_child(&root, Rc::clone(&child)).unwrap();

            assert_eq!(Rc::strong_count(&root), 1);
            assert_eq!(Rc::weak_count(&root), 1);
            assert_eq!(Rc::strong_count(&child), 2);
            assert_eq!(child.parent_name().as_deref(), Some("root"));
        } // `root` drops here because `strong_count` hits 0 despite `Weak` link!

        assert_eq!(child.parent_name(), None);
        assert_eq!(Rc::strong_count(&child), 1);
    }
}
