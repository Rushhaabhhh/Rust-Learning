//! # Track 06 — Smart Pointers & Interior Mutability
//!
//! Covers `Box<T>` recursion and custom `Deref`, `Rc<T>` & `Weak<T>` cycle-free
//! trees, `Cell<T>` & `RefCell<T>` interior mutability, a safe singly-linked stack
//! with iterative `Drop` (preventing stack overflow), and an index-based Arena allocator.

pub mod arena;
pub mod box_deref;
pub mod interior_mutability;
pub mod linked_stack;
pub mod rc_weak;
