//! Functions, statements vs expressions, diverging functions (`!`),
//! and Rust's module & visibility hierarchy (`pub`, `pub(crate)`, `pub(super)`, `pub use`).
//!
//! Visibility Rules:
//! - Everything in Rust is **private by default** to its defining module and child modules.
//! - Child modules CAN see private items in ancestor modules; parent modules CANNOT see
//!   private items in child modules (privacy boundary faces outward).
//! - Struct fields are also private by default, enabling invariant-preserving constructors.

/// Demonstrates block expressions: the final expression without a trailing `;` is the
/// block's value. Adding `;` turns it into a statement evaluating to `()`.
pub fn compute_discounted_price(unit_price: u32, quantity: u32) -> u32 {
    let subtotal = {
        let raw = unit_price.saturating_mul(quantity);
        if quantity >= 10 {
            raw - (raw / 10) // 10% bulk discount (expression!)
        } else {
            raw
        }
    };
    subtotal
}

/// Demonstrates early `return` vs tail expression return.
pub fn safe_reciprocal(x: f64) -> Option<f64> {
    if x == 0.0 {
        return None;
    }
    Some(1.0 / x)
}

/// Diverging function returning the Never type (`!`): never returns normally.
/// Because `!` coerces to ANY type `T`, functions like `panic!`, `continue`, and `break`
/// fit cleanly inside `match` arms or `if/else` expressions.
pub fn unreachable_branch(msg: &str) -> ! {
    panic!("invariant violated: {msg}")
}

/// Internal submodule showcasing privacy boundaries and `pub use` re-exports.
pub mod banking {
    /// Only accessible inside this crate (`pub(crate)`), hidden from external crate consumers.
    pub(crate) const MIN_INITIAL_DEPOSIT: u64 = 100;

    /// Encapsulated account: `balance` is private so external code cannot mutate it arbitrarily.
    #[derive(Debug, PartialEq, Eq)]
    pub struct Account {
        owner: String,
        balance: u64,
    }

    impl Account {
        pub fn open(owner: impl Into<String>, initial_deposit: u64) -> Result<Self, &'static str> {
            if initial_deposit < MIN_INITIAL_DEPOSIT {
                return Err("initial deposit below minimum");
            }
            Ok(Self {
                owner: owner.into(),
                balance: initial_deposit,
            })
        }

        pub fn owner(&self) -> &str {
            &self.owner
        }

        pub fn balance(&self) -> u64 {
            self.balance
        }

        pub fn deposit(&mut self, amount: u64) {
            self.balance = self.balance.saturating_add(amount);
        }

        pub fn withdraw(&mut self, amount: u64) -> Result<u64, &'static str> {
            if amount > self.balance {
                return Err("insufficient funds");
            }
            self.balance -= amount;
            Ok(self.balance)
        }
    }

    mod audit {
        /// Visible only to the parent module (`banking`), not outside `banking`.
        pub(super) fn format_summary(acc: &super::Account) -> String {
            // Child module can inspect `acc.owner` and `acc.balance` directly!
            format!("{}: {}", acc.owner, acc.balance)
        }
    }

    pub fn audit_line(acc: &Account) -> String {
        audit::format_summary(acc)
    }
}

/// Idiomatic facade re-export: callers can import `foundations::modules_visibility::Account`
/// without knowing the internal `banking` submodule layout.
pub use banking::Account;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_expression_applies_bulk_discount() {
        assert_eq!(compute_discounted_price(100, 5), 500);
        assert_eq!(compute_discounted_price(100, 10), 900);
    }

    #[test]
    fn early_return_handles_zero_reciprocal() {
        assert_eq!(safe_reciprocal(0.0), None);
        assert_eq!(safe_reciprocal(4.0), Some(0.25));
    }

    #[test]
    fn account_enforces_invariants_via_private_fields() {
        assert!(Account::open("Alice", 50).is_err());

        let mut acc = Account::open("Alice", 250).expect("valid opening deposit");
        assert_eq!(acc.owner(), "Alice");
        assert_eq!(acc.balance(), 250);

        acc.deposit(150);
        assert_eq!(acc.balance(), 400);
        assert_eq!(acc.withdraw(500), Err("insufficient funds"));
        assert_eq!(acc.withdraw(100), Ok(300));
        assert_eq!(banking::audit_line(&acc), "Alice: 300");
    }

    #[test]
    #[should_panic(expected = "invariant violated: bad state")]
    fn diverging_function_panics_as_never_type() {
        let _value: i32 = unreachable_branch("bad state");
    }
}
