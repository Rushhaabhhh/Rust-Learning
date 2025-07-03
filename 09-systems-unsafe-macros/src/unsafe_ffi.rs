//! Safe abstractions over `unsafe` Rust: raw pointers, manual `split_at_mut`,
//! `#[repr(C)]` FFI-compatible structs, and disciplined `// SAFETY:` invariants.
//!
//! The 5 `unsafe` Superpowers (everything else — borrow checking, types — stays ON!):
//! 1. Dereference a raw pointer (`*const T`, `*mut T`)
//! 2. Call an `unsafe` function or FFI (`extern "C"`) function
//! 3. Access or modify a mutable `static` variable
//! 4. Implement an `unsafe` trait (`Send`, `Sync`)
//! 5. Access fields of a `union`

use std::slice;

/// Re-implementation of `slice::split_at_mut` showing how Rust wraps minimal,
/// mathematically-proven `unsafe` blocks inside a 100% safe public API.
pub fn my_split_at_mut<T>(values: &mut [T], mid: usize) -> Option<(&mut [T], &mut [T])> {
    let len = values.len();
    if mid > len {
        return None;
    }
    let ptr = values.as_mut_ptr();
    // SAFETY:
    // 1. `ptr` is valid for `len` contiguous initialized `T`s borrowed exclusively via `&mut [T]`.
    // 2. `mid <= len`, so `[0..mid)` and `[mid..len)` are in-bounds and strictly non-overlapping.
    // 3. Returned slices inherit the lifetime of `values`, preserving Aliasing XOR Mutability.
    unsafe {
        let left = slice::from_raw_parts_mut(ptr, mid);
        let right = slice::from_raw_parts_mut(ptr.add(mid), len - mid);
        Some((left, right))
    }
}

/// C-ABI compatible packet header (`#[repr(C)]`) guaranteeing field order and padding
/// matching a C `struct PacketHeader { uint16_t magic; uint8_t version; uint8_t flags; uint32_t len; };`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CCompatHeader {
    pub magic: u16,
    pub version: u8,
    pub flags: u8,
    pub payload_len: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn my_split_at_mut_safely_partitions_mutable_slices() {
        let mut arr = [10, 20, 30, 40, 50];
        let (left, right) = my_split_at_mut(&mut arr, 2).expect("valid split");
        left[0] = 99;
        right[2] = 77;
        assert_eq!(arr, [99, 20, 30, 40, 77]);
        assert!(my_split_at_mut(&mut arr, 6).is_none());
    }

    #[test]
    fn checked_split_handles_empty_and_boundary_slices() {
        let mut data = [1, 2];
        let (left, right) = my_split_at_mut(&mut data, 0).unwrap();
        assert!(left.is_empty());
        assert_eq!(right, &[1, 2]);
        let (left, right) = my_split_at_mut(&mut data, 2).unwrap();
        assert_eq!(left, &[1, 2]);
        assert!(right.is_empty());
        let (left, right) = my_split_at_mut::<()>(&mut [], 0).unwrap();
        assert!(left.is_empty() && right.is_empty());
    }

    #[test]
    fn repr_c_header_has_exact_8_byte_abi_layout() {
        assert_eq!(std::mem::size_of::<CCompatHeader>(), 8);
        assert_eq!(std::mem::align_of::<CCompatHeader>(), 4);
    }
}
