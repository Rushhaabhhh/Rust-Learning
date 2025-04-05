//! Move semantics, `Copy` vs `Clone`, deterministic `Drop` order, partial moves,
//! and `std::mem::{take, replace, swap}` ownership tricks.

use std::cell::RefCell;
use std::rc::Rc;

/// Small stack-only value that implements `Copy` (bitwise copy leaves source valid).
/// Note: A type can implement `Copy` ONLY if all its fields are `Copy` AND it does NOT
/// implement `Drop`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point2D {
    pub x: i32,
    pub y: i32,
}

/// Resource-owning type that logs its exact drop event into a shared trace vector,
/// proving deterministic LIFO destruction order at scope exit.
#[derive(Debug)]
pub struct TrackedResource {
    name: &'static str,
    log: Rc<RefCell<Vec<&'static str>>>,
}

impl TrackedResource {
    pub fn new(name: &'static str, log: Rc<RefCell<Vec<&'static str>>>) -> Self {
        Self { name, log }
    }
}

impl Drop for TrackedResource {
    fn drop(&mut self) {
        self.log.borrow_mut().push(self.name);
    }
}

/// Demonstrates LIFO local drop order AND early drop via `std::mem::drop`.
pub fn record_drop_order() -> Vec<&'static str> {
    let log = Rc::new(RefCell::new(Vec::new()));
    {
        let _first = TrackedResource::new("first", Rc::clone(&log));
        let second = TrackedResource::new("second", Rc::clone(&log));
        let _third = TrackedResource::new("third", Rc::clone(&log));

        // Force `second` to release early (e.g., releasing a lock before I/O)
        drop(second);
        // Remaining locals drop in reverse declaration order: `_third`, then `_first`.
    }
    let result = log.borrow().clone();
    result
}

/// Demonstrates partial move out of a struct: moving one non-Copy field leaves
/// the other fields independently readable, while invalidating the whole struct binding.
#[derive(Debug)]
pub struct Session {
    pub id: u64,
    pub token: String,
}

pub fn extract_token_and_id(session: Session) -> (u64, String) {
    let token = session.token; // moves `token` out of `session`
    let id = session.id; // still valid! `id` was not moved and is `Copy`
    (id, token)
}

/// Demonstrates `std::mem::take` and `std::mem::replace` to move an owned value
/// out of a `&mut Self` without cloning or violating ownership invariants.
#[derive(Debug, PartialEq, Eq)]
pub struct DraftBuffer {
    content: String,
}

impl DraftBuffer {
    pub fn new(initial: impl Into<String>) -> Self {
        Self {
            content: initial.into(),
        }
    }

    /// Takes ownership of the inner `String`, leaving an empty `String::default()` behind.
    /// Zero heap allocation or cloning!
    pub fn flush(&mut self) -> String {
        std::mem::take(&mut self.content)
    }

    /// Swaps in a new `String` and returns the previous owned `String`.
    pub fn replace_content(&mut self, next: String) -> String {
        std::mem::replace(&mut self.content, next)
    }

    pub fn is_empty(&self) -> bool {
        self.content.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_types_remain_usable_after_assignment() {
        let p1 = Point2D { x: 3, y: 4 };
        let p2 = p1; // bitwise Copy
        assert_eq!(p1, p2);
    }

    #[test]
    fn drop_order_is_deterministic_lifo_with_explicit_drop() {
        assert_eq!(record_drop_order(), vec!["second", "third", "first"]);
    }

    #[test]
    fn partial_move_extracts_non_copy_field_cleanly() {
        let session = Session {
            id: 42,
            token: String::from("tok_abc"),
        };
        assert_eq!(extract_token_and_id(session), (42, String::from("tok_abc")));
    }

    #[test]
    fn mem_take_and_replace_move_out_of_mutable_reference_without_cloning() {
        let mut buf = DraftBuffer::new("hello world");
        let old = buf.replace_content(String::from("next draft"));
        assert_eq!(old, "hello world");

        let flushed = buf.flush();
        assert_eq!(flushed, "next draft");
        assert!(buf.is_empty());
    }
}
