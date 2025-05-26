//! Operator overloading (`std::ops::{Add, Sub, Mul}`), Newtype wrappers,
//! and bypassing Rust's Orphan Rule safely.
//!
//! Orphan Rule (Coherence):
//! You may implement a trait `T` for a type `S` ONLY if either `T` OR `S` is defined
//! in your own crate. This prevents two dependencies from defining conflicting impls
//! for the same `(Trait, Type)` pair.
//! Workaround: wrap the foreign type in a local zero-cost tuple struct (**Newtype**).

use std::fmt;
use std::ops::{Add, Mul, Sub};

/// 2D vector with operator overloading via `std::ops`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

impl Add for Vec2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for Vec2 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

/// Scalar multiplication (`Vec2 * f64`) using a non-default `Rhs` type parameter on `Mul`.
impl Mul<f64> for Vec2 {
    type Output = Self;

    fn mul(self, scalar: f64) -> Self::Output {
        Self::new(self.x * scalar, self.y * scalar)
    }
}

/// Newtype wrapper around foreign `Vec<String>` so we can implement foreign `fmt::Display`
/// without violating the Orphan Rule (zero runtime overhead).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvRow(pub Vec<String>);

impl fmt::Display for CsvRow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.join(","))
    }
}

/// Type-safe units preventing Mars Climate Orbiter-style bugs at compile time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Meters(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Millimeters(pub u64);

/// Converts to millimeters and returns `None` if either arithmetic step overflows.
impl Add<Millimeters> for Meters {
    type Output = Option<Millimeters>;

    fn add(self, rhs: Millimeters) -> Self::Output {
        self.0
            .checked_mul(1000)?
            .checked_add(rhs.0)
            .map(Millimeters)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vec2_operator_overloading() {
        let a = Vec2::new(3.0, 4.0);
        let b = Vec2::new(1.0, -2.0);
        assert_eq!(a + b, Vec2::new(4.0, 2.0));
        assert_eq!(a - b, Vec2::new(2.0, 6.0));
        assert_eq!(a * 2.0, Vec2::new(6.0, 8.0));
    }

    #[test]
    fn newtype_bypasses_orphan_rule_with_zero_cost() {
        let row = CsvRow(vec!["rust".into(), "systems".into(), "fast".into()]);
        assert_eq!(row.to_string(), "rust,systems,fast");
        assert_eq!(
            std::mem::size_of::<CsvRow>(),
            std::mem::size_of::<Vec<String>>()
        );
    }

    #[test]
    fn mixed_unit_addition_converts_safely() {
        assert_eq!(Meters(2) + Millimeters(350), Some(Millimeters(2350)));
        assert_eq!(Meters(u64::MAX) + Millimeters(0), None);
        assert_eq!(Meters(1) + Millimeters(u64::MAX), None);
    }
}
