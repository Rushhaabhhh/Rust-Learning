//! `Box<T>` heap indirection for recursive ASTs, custom smart pointers via `Deref`/`DerefMut`,
//! and automatic Deref coercion chains.

use std::ops::{Deref, DerefMut};

/// Recursive arithmetic expression tree: `Box<Expr>` gives `Expr` a known compile-time size
/// (pointer width) instead of infinite size.
#[derive(Debug, PartialEq)]
pub enum Expr {
    Literal(i64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Neg(Box<Expr>),
}

impl Expr {
    pub fn eval(&self) -> i64 {
        match self {
            Expr::Literal(v) => *v,
            Expr::Add(l, r) => l.eval() + r.eval(),
            Expr::Mul(l, r) => l.eval() * r.eval(),
            Expr::Neg(inner) => -inner.eval(),
        }
    }
}

/// Custom single-owner smart pointer demonstrating `Deref`, `DerefMut`, and `Drop`.
#[derive(Debug, PartialEq, Eq)]
pub struct MyBox<T>(T);

impl<T> MyBox<T> {
    pub fn new(value: T) -> Self {
        Self(value)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> DerefMut for MyBox<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

/// Demonstrates Deref coercion: `&MyBox<String>` -> `&String` -> `&str` automatically!
pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_recursive_boxed_expression_tree() {
        // -(2 + (3 * 4)) = -14
        let ast = Expr::Neg(Box::new(Expr::Add(
            Box::new(Expr::Literal(2)),
            Box::new(Expr::Mul(
                Box::new(Expr::Literal(3)),
                Box::new(Expr::Literal(4)),
            )),
        )));
        assert_eq!(ast.eval(), -14);
    }

    #[test]
    fn deref_and_deref_mut_enable_transparent_coercion() {
        let mut boxed_name = MyBox::new(String::from("Rust"));
        assert_eq!(greet(&boxed_name), "Hello, Rust!");
        boxed_name.push_str("acean");
        assert_eq!(*boxed_name, "Rustacean");
    }
}
