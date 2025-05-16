//! Generics, trait bounds, `where` clauses, associated types vs generic parameters,
//! default trait methods, and blanket implementations.
//!
//! Mental Model — Associated Type vs Generic Parameter:
//! - Use an **associated type** (`type Item;`) when a type should have **only ONE**
//!   logical implementation of the trait (e.g., `Iterator::Item`, `Repository::Entity`).
//! - Use a **generic parameter** (`trait Convert<T>`) when a type can implement the
//!   trait **multiple times** for different target types (e.g., `From<u8>`, `From<u16>`).

use std::collections::HashMap;
use std::hash::Hash;

/// Trait with associated types `Id` and `Entity`, plus a default method `exists`.
pub trait Repository {
    type Id: Eq + Hash;
    type Entity;

    fn insert(&mut self, id: Self::Id, entity: Self::Entity);
    fn find(&self, id: &Self::Id) -> Option<&Self::Entity>;

    /// Default trait method built on top of required methods.
    fn exists(&self, id: &Self::Id) -> bool {
        self.find(id).is_some()
    }
}

/// Generic in-memory repository implementing `Repository` for any `(K, V)`.
#[derive(Debug, Default)]
pub struct InMemoryRepo<K, V> {
    store: HashMap<K, V>,
}

impl<K, V> InMemoryRepo<K, V> {
    pub fn new() -> Self {
        Self {
            store: HashMap::new(),
        }
    }
}

impl<K, V> Repository for InMemoryRepo<K, V>
where
    K: Eq + Hash,
{
    type Id = K;
    type Entity = V;

    fn insert(&mut self, id: Self::Id, entity: Self::Entity) {
        self.store.insert(id, entity);
    }

    fn find(&self, id: &Self::Id) -> Option<&Self::Entity> {
        self.store.get(id)
    }
}

/// Extension trait + Blanket implementation: gives `.summarize_all()` to EVERY type
/// that implements `std::fmt::Display`!
pub trait SummaryTag {
    fn tag_line(&self, prefix: &str) -> String;
}

impl<T: std::fmt::Display> SummaryTag for T {
    fn tag_line(&self, prefix: &str) -> String {
        format!("[{prefix}] {self}")
    }
}

/// Generic function with clean `where` clause returning a reference to the largest item.
pub fn largest<T>(slice: &[T]) -> Option<&T>
where
    T: Ord,
{
    let mut best = slice.first()?;
    for item in &slice[1..] {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn associated_types_give_clean_repository_signatures() {
        let mut repo: InMemoryRepo<u64, String> = InMemoryRepo::new();
        assert!(!repo.exists(&1));
        repo.insert(1, String::from("Rustacean"));
        assert!(repo.exists(&1));
        assert_eq!(repo.find(&1).map(String::as_str), Some("Rustacean"));
    }

    #[test]
    fn blanket_impl_applies_to_all_display_types() {
        assert_eq!(404u16.tag_line("HTTP"), "[HTTP] 404");
        assert_eq!("ready".tag_line("STATE"), "[STATE] ready");
    }

    #[test]
    fn generic_largest_works_across_ord_types() {
        assert_eq!(largest(&[3, 9, 1, 7]), Some(&9));
        assert_eq!(largest(&["alpha", "zeta", "beta"]), Some(&"zeta"));
        assert_eq!(largest::<i32>(&[]), None);
    }
}
