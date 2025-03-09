//! Intermediate-to-advanced Rust sampler binary.
//!
//! Demonstrates `Result`/`Option`, iterator chains, generics & traits,
//! recursive `Box<T>` smart pointers, `Arc` thread sharing, and a minimal
//! stdlib-only `block_on` executor driving an `async fn` without external crates.

use std::future::Future;
use std::pin::pin;
use std::sync::{mpsc, Arc};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;

fn main() {
    println!("Advanced Rust Concepts!");

    // 1. Error Handling with Result and Option
    match divide(10, 2) {
        Ok(quotient) => println!("Quotient is: {quotient}"),
        Err(e) => println!("Error: {e}"),
    }

    match get_element(&[1, 2, 3], 1) {
        Some(value) => println!("Found element: {value}"),
        None => println!("Element not found"),
    }

    // 2. Iterators and Closures
    let numbers = vec![1, 2, 3, 4, 5];
    let doubled: Vec<_> = numbers.iter().map(|x| x * 2).collect();
    println!("Doubled numbers: {doubled:?}");

    let filtered: Vec<_> = numbers.iter().filter(|&&x| x % 2 == 0).collect();
    println!("Filtered even numbers: {filtered:?}");

    // 3. Generics and Methods
    let p1 = Point { x: 5, y: 10 };
    let p2 = Point { x: 1.0, y: 4.0 };
    println!("Integer Point: {p1:?} | Float Point: {p2:?}");

    let rectangle = Rectangle {
        width: 30,
        height: 50,
    };
    println!("Rectangle area: {}", rectangle.area());

    // 4. Smart Pointers (`Box<T>` breaks infinite recursive type size)
    let list = List::Cons(
        1,
        Box::new(List::Cons(2, Box::new(List::Cons(3, Box::new(List::Nil))))),
    );
    println!("List: {list:?} (len = {})", list.len());

    // 5. Concurrency with `Arc<T>` + OS Threads
    let data = Arc::new(vec![1, 2, 3]);
    let mut handles = Vec::new();
    for id in 0..3 {
        let shared = Arc::clone(&data);
        handles.push(thread::spawn(move || {
            println!("Thread {id} sees: {shared:?}");
        }));
    }
    for handle in handles {
        handle.join().expect("worker thread panicked");
    }

    // 6. Async/Await driven by a minimal stdlib-only single-threaded executor
    let answer = block_on(async_main());
    println!("Async result: {answer}");
}

fn divide(a: i32, b: i32) -> Result<i32, &'static str> {
    if b == 0 {
        Err("Division by zero")
    } else {
        Ok(a / b)
    }
}

fn get_element(array: &[i32], index: usize) -> Option<i32> {
    array.get(index).copied()
}

#[derive(Debug, PartialEq)]
struct Point<T> {
    x: T,
    y: T,
}

#[derive(Debug, PartialEq, Eq)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

#[derive(Debug, PartialEq, Eq)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

impl List {
    fn len(&self) -> usize {
        match self {
            List::Cons(_, tail) => 1 + tail.len(),
            List::Nil => 0,
        }
    }
}

async fn async_main() -> i32 {
    async_work().await
}

async fn async_work() -> i32 {
    42
}

/// Runs one future on the current thread. The single-slot channel coalesces
/// wakeups and preserves a wakeup that arrives before the executor waits.
fn block_on<F: Future>(future: F) -> F::Output {
    struct Notify(mpsc::SyncSender<()>);

    impl Wake for Notify {
        fn wake(self: Arc<Self>) {
            self.wake_by_ref();
        }

        fn wake_by_ref(self: &Arc<Self>) {
            let _ = self.0.try_send(());
        }
    }

    let (send, receive) = mpsc::sync_channel(1);
    let waker = Waker::from(Arc::new(Notify(send)));
    let mut context = Context::from_waker(&waker);
    let mut pinned = pin!(future);
    loop {
        match pinned.as_mut().poll(&mut context) {
            Poll::Ready(value) => return value,
            Poll::Pending => receive.recv().expect("the executor holds its wake sender"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polls_again_after_a_wake_during_poll() {
        let mut pending = true;
        let result = block_on(std::future::poll_fn(|context| {
            if pending {
                pending = false;
                context.waker().wake_by_ref();
                Poll::Pending
            } else {
                Poll::Ready(42)
            }
        }));
        assert_eq!(result, 42);
    }

    #[test]
    fn divides_and_handles_zero() {
        assert_eq!(divide(10, 2), Ok(5));
        assert_eq!(divide(10, 0), Err("Division by zero"));
    }

    #[test]
    fn gets_slice_elements_safely() {
        assert_eq!(get_element(&[10, 20, 30], 1), Some(20));
        assert_eq!(get_element(&[10, 20, 30], 9), None);
    }

    #[test]
    fn computes_box_list_length_and_runs_async_future() {
        let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));
        assert_eq!(list.len(), 2);
        assert_eq!(block_on(async_main()), 42);
    }
}
