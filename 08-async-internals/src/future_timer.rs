//! Hand-written `Future` implementations: `YieldOnce` and a timer-thread-backed `TimerFuture`
//! that properly registers and invokes `cx.waker().clone().wake()`.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::thread;
use std::time::Duration;

/// Simple state-machine `Future`: yields `Poll::Pending` once (re-waking itself immediately),
/// then returns `Poll::Ready(())` on the second poll — letting other tasks run cooperatively.
#[derive(Default)]
pub struct YieldOnce {
    yielded: bool,
}

impl Future for YieldOnce {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.yielded {
            Poll::Ready(())
        } else {
            self.yielded = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

struct TimerState {
    completed: bool,
    waker: Option<Waker>,
}

/// Real non-busy-spinning `TimerFuture`: spawns a lightweight timer sleeper that marks
/// completion and calls `waker.wake()` to reschedule the task on the executor!
pub struct TimerFuture {
    state: Arc<Mutex<TimerState>>,
}

impl TimerFuture {
    pub fn after(duration: Duration) -> Self {
        let state = Arc::new(Mutex::new(TimerState {
            completed: false,
            waker: None,
        }));
        let thread_state = Arc::clone(&state);
        thread::spawn(move || {
            thread::sleep(duration);
            let waker = {
                let mut guard = thread_state.lock().expect("timer mutex poisoned");
                guard.completed = true;
                guard.waker.take()
            };
            if let Some(waker) = waker {
                waker.wake();
            }
        });
        Self { state }
    }
}

impl Future for TimerFuture {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut guard = self.state.lock().expect("timer mutex poisoned");
        if guard.completed {
            Poll::Ready(())
        } else {
            // Always update the stored Waker in case the task migrated executors!
            guard.waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::pin::pin;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::task::Wake;

    struct CountWaker(AtomicUsize);
    impl Wake for CountWaker {
        fn wake(self: Arc<Self>) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    #[test]
    fn yield_once_returns_pending_then_ready_and_notifies_waker() {
        let counter = Arc::new(CountWaker(AtomicUsize::new(0)));
        let waker = Waker::from(Arc::clone(&counter));
        let mut cx = Context::from_waker(&waker);
        let mut fut = pin!(YieldOnce::default());

        assert_eq!(fut.as_mut().poll(&mut cx), Poll::Pending);
        assert_eq!(counter.0.load(Ordering::SeqCst), 1);
        assert_eq!(fut.as_mut().poll(&mut cx), Poll::Ready(()));
    }
}
