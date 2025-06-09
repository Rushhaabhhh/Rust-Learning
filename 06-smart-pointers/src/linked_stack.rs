//! Safe singly-linked stack (inspired by *Learning Rust With Entirely Too Many Linked Lists*)
//! with `push`, `pop`, `peek`, `Iter`, `IntoIter`, and **iterative `Drop`** so dropping a
//! 100,000-node list never overflows the call stack!

type Link<T> = Option<Box<Node<T>>>;

struct Node<T> {
    elem: T,
    next: Link<T>,
}

#[derive(Default)]
pub struct LinkedStack<T> {
    head: Link<T>,
    len: usize,
}

impl<T> LinkedStack<T> {
    pub fn new() -> Self {
        Self { head: None, len: 0 }
    }

    pub fn push(&mut self, elem: T) {
        let new_node = Box::new(Node {
            elem,
            next: self.head.take(),
        });
        self.head = Some(new_node);
        self.len += 1;
    }

    pub fn pop(&mut self) -> Option<T> {
        self.head.take().map(|node| {
            self.head = node.next;
            self.len -= 1;
            node.elem
        })
    }

    pub fn peek(&self) -> Option<&T> {
        self.head.as_deref().map(|node| &node.elem)
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head.as_deref(),
        }
    }
}

/// Iterative `Drop`: compiler-generated recursive drop would blow the stack on deep lists.
impl<T> Drop for LinkedStack<T> {
    fn drop(&mut self) {
        let mut cur = self.head.take();
        while let Some(mut boxed) = cur {
            cur = boxed.next.take();
        }
    }
}

pub struct Iter<'a, T> {
    next: Option<&'a Node<T>>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        self.next.map(|node| {
            self.next = node.next.as_deref();
            &node.elem
        })
    }
}

pub struct IntoIter<T>(LinkedStack<T>);

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.pop()
    }
}

impl<T> IntoIterator for LinkedStack<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        IntoIter(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_pop_peek_and_iterators() {
        let mut stack = LinkedStack::new();
        assert!(stack.is_empty());
        stack.push(10);
        stack.push(20);
        stack.push(30);

        assert_eq!(stack.len(), 3);
        assert_eq!(stack.peek(), Some(&30));
        assert_eq!(stack.iter().copied().collect::<Vec<_>>(), vec![30, 20, 10]);
        assert_eq!(stack.pop(), Some(30));
        assert_eq!(stack.into_iter().collect::<Vec<_>>(), vec![20, 10]);
    }

    #[test]
    fn iterative_drop_handles_deep_lists_without_stack_overflow() {
        let mut big = LinkedStack::new();
        for i in 0..50_000 {
            big.push(i);
        }
        assert_eq!(big.len(), 50_000);
        drop(big); // would overflow stack with naive recursive Drop!
    }
}
