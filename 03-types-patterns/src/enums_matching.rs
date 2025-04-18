//! Algebraic Data Types (Sum types / tagged unions), exhaustive `match`,
//! `if let`, `while let`, `let ... else`, `matches!`, and niche optimization.
//!
//! Mental Model — Product vs Sum Types:
//! - A **struct** is a Product Type (`A AND B`): size ≈ sum of field sizes (+ alignment).
//! - An **enum** is a Sum Type (`A OR B OR C`): size ≈ discriminant tag + max variant size.
//! - **Niche Optimization:** When a type has unused bit patterns (e.g., `NonZeroU64` cannot be 0,
//!   references `&T` cannot be null), `Option<NonZeroU64>` stores `None` in the 0 bit-pattern,
//!   making `size_of::<Option<NonZeroU64>>() == 8` (ZERO extra tag bytes!).

use std::num::NonZeroU64;

/// Tagged-union modeling a payment lifecycle with data attached per state,
/// making illegal states (like a refunded payment without a reason) unrepresentable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaymentState {
    Pending {
        amount_cents: u64,
    },
    Authorized {
        auth_code: String,
        amount_cents: u64,
    },
    Captured {
        transaction_id: NonZeroU64,
        amount_cents: u64,
    },
    Refunded {
        transaction_id: NonZeroU64,
        reason: String,
    },
}

impl PaymentState {
    /// Exhaustive `match`: if a new variant is added later, the compiler forces
    /// updating every `match` site automatically.
    pub fn summary(&self) -> String {
        match self {
            PaymentState::Pending { amount_cents } => format!("pending:{amount_cents}"),
            PaymentState::Authorized {
                auth_code,
                amount_cents,
            } => format!("authorized:{auth_code}:{amount_cents}"),
            PaymentState::Captured {
                transaction_id,
                amount_cents,
            } => format!("captured:{transaction_id}:{amount_cents}"),
            PaymentState::Refunded {
                transaction_id,
                reason,
            } => format!("refunded:{transaction_id}:{reason}"),
        }
    }

    /// Uses `matches!` macro for crisp boolean variant checks.
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            PaymentState::Captured { .. } | PaymentState::Refunded { .. }
        )
    }
}

/// Demonstrates `let ... else` (stabilized in Rust 1.65): binds variables in the happy path
/// and diverges early on mismatch without nested indentation pyramids.
pub fn extract_authorized_cents(state: &PaymentState) -> Option<u64> {
    let PaymentState::Authorized { amount_cents, .. } = state else {
        return None;
    };
    Some(*amount_cents)
}

/// Use `if let` when a single variant matters and all other variants can be ignored.
pub fn refund_reason(state: &PaymentState) -> Option<&str> {
    if let PaymentState::Refunded { reason, .. } = state {
        return Some(reason);
    }
    None
}

/// Demonstrates `while let` draining a stack until `pop()` returns `None`.
pub fn drain_sum(stack: &mut Vec<i32>) -> i32 {
    let mut sum = 0;
    while let Some(value) = stack.pop() {
        sum += value;
    }
    sum
}

/// Proves Rust's zero-cost niche optimization for `Option<NonZeroU64>` and `Option<&u64>`.
pub fn niche_sizes() -> (usize, usize, usize, usize) {
    (
        std::mem::size_of::<NonZeroU64>(),
        std::mem::size_of::<Option<NonZeroU64>>(),
        std::mem::size_of::<&u64>(),
        std::mem::size_of::<Option<&u64>>(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_match_and_terminal_checks() {
        let pending = PaymentState::Pending { amount_cents: 1500 };
        assert_eq!(pending.summary(), "pending:1500");
        assert!(!pending.is_terminal());

        let tx = NonZeroU64::new(999).unwrap();
        let captured = PaymentState::Captured {
            transaction_id: tx,
            amount_cents: 1500,
        };
        assert_eq!(captured.summary(), "captured:999:1500");
        assert!(captured.is_terminal());
    }

    #[test]
    fn let_else_extracts_matching_variant_cleanly() {
        let auth = PaymentState::Authorized {
            auth_code: "AUTH-42".into(),
            amount_cents: 4200,
        };
        assert_eq!(extract_authorized_cents(&auth), Some(4200));
        assert_eq!(
            extract_authorized_cents(&PaymentState::Pending { amount_cents: 100 }),
            None
        );
    }

    #[test]
    fn if_let_borrows_the_refund_reason() {
        let refunded = PaymentState::Refunded {
            transaction_id: NonZeroU64::new(1).unwrap(),
            reason: "duplicate".into(),
        };
        assert_eq!(refund_reason(&refunded), Some("duplicate"));
        assert_eq!(
            refund_reason(&PaymentState::Pending { amount_cents: 500 }),
            None
        );
    }

    #[test]
    fn while_let_drains_stack() {
        let mut s = vec![10, 20, 30];
        assert_eq!(drain_sum(&mut s), 60);
        assert!(s.is_empty());
    }

    #[test]
    fn niche_optimization_adds_zero_bytes_to_option_of_nonzero_and_refs() {
        let (nz, opt_nz, r, opt_r) = niche_sizes();
        assert_eq!(nz, opt_nz);
        assert_eq!(r, opt_r);
    }
}
