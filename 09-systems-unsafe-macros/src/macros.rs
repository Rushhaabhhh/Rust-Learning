//! Declarative macros (`macro_rules!`): token-tree pattern matching, repetitions
//! (`$(...),*`), hygiene, and building tiny compile-time DSLs.

/// Ergonomic `HashMap` literal macro: `hash_map! { "a" => 1, "b" => 2 }`.
#[macro_export]
macro_rules! hash_map {
    () => {
        ::std::collections::HashMap::new()
    };
    ( $( $key:expr => $val:expr ),+ $(,)? ) => {{
        let mut map = ::std::collections::HashMap::new();
        $(
            map.insert($key, $val);
        )+
        map
    }};
}

/// Counts tokens at compile time using recursive macro expansion (zero runtime cost!).
#[macro_export]
macro_rules! count_exprs {
    () => { 0usize };
    ($head:expr $(, $tail:expr)* $(,)?) => {
        1usize + $crate::count_exprs!($($tail),*)
    };
}

/// Generates a strongly-typed newtype ID struct with `Debug, Clone, Copy, PartialEq, Eq, Hash`.
#[macro_export]
macro_rules! define_id_type {
    ($name:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(pub u64);

        impl $name {
            pub const fn new(raw: u64) -> Self {
                Self(raw)
            }

            pub const fn get(self) -> u64 {
                self.0
            }
        }
    };
}

define_id_type!(OrderId);
define_id_type!(CustomerId);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_map_macro_handles_empty_and_trailing_commas() {
        let empty: std::collections::HashMap<&str, i32> = hash_map! {};
        assert!(empty.is_empty());

        let ports = hash_map! {
            "http" => 80,
            "https" => 443,
        };
        assert_eq!(ports["http"], 80);
        assert_eq!(ports["https"], 443);
    }

    #[test]
    fn count_exprs_evaluates_at_compile_time() {
        const N: usize = count_exprs!("a", "b", "c", "d");
        assert_eq!(N, 4);
        assert_eq!(count_exprs!(), 0);
    }

    #[test]
    fn define_id_type_generates_distinct_compile_time_ids() {
        let o = OrderId::new(10);
        let c = CustomerId::new(10);
        assert_eq!(o.get(), c.get());
    }
}
