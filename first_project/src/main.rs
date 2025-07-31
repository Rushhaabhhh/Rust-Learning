//! Original starter walkthrough for Rust fundamentals.
//!
//! Preserves the initial examples (primitives, control flow, ownership,
//! borrowing, vectors, structs, enums) with fixed scoping, accurate
//! stack-vs-heap notes, and automated unit tests.

#[derive(Debug, PartialEq, Eq)]
struct Rectangle {
    width: u32,
    height: u32,
}

#[derive(Debug, PartialEq, Eq)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

fn main() {
    println!("Hello, world!");

    // Primitive data types (variables are immutable by default)
    // i: signed integer | u: unsigned integer | f: float | bool | char
    let x: i32 = 5;
    let y = x + 1;
    println!("x + 1 is {y}");

    // Variables become mutable with the `mut` keyword
    let mut a = 5;
    println!("a before mutation is {a}");
    a = 6;
    println!("a is {a}");

    let is_bool: bool = true;
    println!("Boolean value is {is_bool}");

    // String literals (`&'static str`) live in the binary's read-only data segment.
    // Owned `String` values allocate their UTF-8 byte buffer on the heap.
    let greeting: &str = "Hello, world!";
    println!("{greeting}");

    // Tuples
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (_x, y, _z) = tup;
    println!("The value of y is: {y}");

    // Fixed-size stack arrays
    let arr: [i32; 4] = [1, 2, 3, 4];
    println!("Array element at index 2 is: {}", arr[2]);

    // Conditionals
    let condition = true;
    if condition {
        println!("Condition is true");
    } else {
        println!("Condition is false");
    }

    // For loop (`_i` marks an intentionally unused loop index)
    let mut counter = 0;
    for _i in 0..10 {
        counter += 1;
        println!("Counter is {counter}");
    }

    // While loop
    let mut number = 3;
    while number != 0 {
        println!("{number}");
        number -= 1;
    }
    println!("Liftoff!");

    // Functions
    println!("The sum of 5 and 6 is {}", add(5, 6));

    // Ownership: `String` moves (not Copy); `i32` implements `Copy`
    let s = String::from("hello");
    takes_ownership(s);

    let copy_val = 5;
    makes_copy(copy_val);

    // Borrowing: immutable (`&T`) and mutable (`&mut T`) references
    let mut s1 = String::from("hello");
    let len = calculate_length(&s1);
    println!("The length of '{s1}' is {len}.");

    change(&mut s1);
    println!("Changed string: {s1}");

    // Vectors (growable heap-allocated contiguous arrays)
    let mut v = vec![1, 2, 3];
    v.push(4);
    for elem in &v {
        println!("Vector element: {elem}");
    }

    // Structs
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };
    println!("Rectangle area: {}", area(&rect1));

    // Enums & Pattern Matching
    let samples = [
        Message::Quit,
        Message::Move { x: 4, y: -2 },
        Message::Write(String::from("Hello")),
        Message::ChangeColor(255, 128, 0),
    ];
    for msg in samples {
        println!("{}", describe_message(&msg));
    }
}

fn add(x: i32, y: i32) -> i32 {
    x + y
}

fn takes_ownership(some_string: String) {
    println!("String taken: {some_string}");
}

fn makes_copy(some_integer: i32) {
    println!("Integer copied: {some_integer}");
}

fn calculate_length(s: &str) -> usize {
    s.len()
}

fn change(some_string: &mut String) {
    some_string.push_str(", world!");
}

fn area(rect: &Rectangle) -> u32 {
    rect.width * rect.height
}

fn describe_message(msg: &Message) -> String {
    match msg {
        Message::Quit => String::from("Quit"),
        Message::Move { x, y } => format!("Move to ({x}, {y})"),
        Message::Write(text) => format!("Write: {text}"),
        Message::ChangeColor(r, g, b) => format!("Change color to ({r}, {g}, {b})"),
    }
}

// ============================================================================
// Memory Management Quick Notes
// ============================================================================
//
// 1. Memory Strategies:
//    - Garbage-collected languages (Java, JS, Go): runtime GC frees unused
//      heap memory automatically at the cost of runtime overhead / GC pauses.
//    - Manual memory languages (C, C++): programmer allocates/frees manually;
//      fast, but vulnerable to use-after-free, double-free, and leaks.
//    - Rust: compile-time Ownership, Borrowing, and Lifetimes guarantee memory
//      safety with deterministic RAII (`Drop`) and zero GC pauses.
//
// 2. Stack vs Heap:
//    - Stack: LIFO frames storing fixed-size values known at compile time
//      (scalars, fixed arrays, pointers, function locals). Fast pointer bump.
//    - Heap: Dynamically sized or growable allocations managed by the
//      allocator (`String`, `Vec<T>`, `Box<T>`). A small fixed-size handle
//      (ptr, len, cap) lives on the stack and points into the heap buffer.
//
// 3. Ownership Rules:
//    - Each value in Rust has a single owner at any point in time.
//    - When the owner goes out of scope, Rust runs `Drop` deterministically.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_sum_and_rectangle_area() {
        assert_eq!(add(5, 6), 11);
        let rect = Rectangle {
            width: 30,
            height: 50,
        };
        assert_eq!(area(&rect), 1500);
    }

    #[test]
    fn borrows_and_mutates_string() {
        let mut s = String::from("hello");
        assert_eq!(calculate_length(&s), 5);
        change(&mut s);
        assert_eq!(s, "hello, world!");
    }

    #[test]
    fn matches_all_message_variants() {
        assert_eq!(describe_message(&Message::Quit), "Quit");
        assert_eq!(
            describe_message(&Message::Move { x: 1, y: 2 }),
            "Move to (1, 2)"
        );
        assert_eq!(describe_message(&Message::Write("hi".into())), "Write: hi");
        assert_eq!(
            describe_message(&Message::ChangeColor(1, 2, 3)),
            "Change color to (1, 2, 3)"
        );
    }
}
