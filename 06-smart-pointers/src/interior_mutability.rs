//! Interior mutability with `Cell<T>` (for `Copy` types, zero runtime borrow cost)
//! and `RefCell<T>` (runtime-checked Aliasing XOR Mutability for any `T`).

use std::cell::{Cell, RefCell};

/// Mock messenger using `RefCell` to record sent messages through an immutable `&self` trait API.
pub trait Logger {
    fn log(&self, msg: &str);
}

#[derive(Debug, Default)]
pub struct InMemoryLogger {
    entries: RefCell<Vec<String>>,
    /// `Cell<usize>` mutates a `Copy` counter through `&self` with zero borrow flags.
    call_count: Cell<usize>,
}

impl InMemoryLogger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn calls(&self) -> usize {
        self.call_count.get()
    }

    pub fn entries(&self) -> Vec<String> {
        self.entries.borrow().clone()
    }

    /// Demonstrates non-panicking `try_borrow_mut()` when conflicting borrows might exist.
    pub fn try_append(&self, msg: &str) -> Result<(), &'static str> {
        let mut guard = self
            .entries
            .try_borrow_mut()
            .map_err(|_| "logger is currently borrowed")?;
        guard.push(msg.to_string());
        self.call_count.set(self.call_count.get() + 1);
        Ok(())
    }
}

impl Logger for InMemoryLogger {
    fn log(&self, msg: &str) {
        self.entries.borrow_mut().push(msg.to_string());
        self.call_count.set(self.call_count.get() + 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cell_and_refcell_allow_safe_interior_mutability() {
        let logger = InMemoryLogger::new();
        logger.log("boot");
        logger.log("ready");
        assert_eq!(logger.calls(), 2);
        assert_eq!(logger.entries(), vec!["boot", "ready"]);
    }

    #[test]
    fn try_borrow_mut_detects_overlapping_borrow_without_panicking() {
        let logger = InMemoryLogger::new();
        let _active_read = logger.entries.borrow();
        assert_eq!(
            logger.try_append("blocked"),
            Err("logger is currently borrowed")
        );
        drop(_active_read);
        assert_eq!(logger.try_append("accepted"), Ok(()));
    }
}
