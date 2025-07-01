//! Real event-driven single-threaded async task executor built with `std::task::Wake`
//! and `std::sync::mpsc::channel` — zero busy-spinning!

use std::future::Future;
use std::pin::Pin;
use std::sync::{mpsc, Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};

type BoxFuture = Pin<Box<dyn Future<Output = ()> + Send + 'static>>;

struct Task {
    future: Mutex<Option<BoxFuture>>,
    task_sender: mpsc::Sender<Arc<Task>>,
}

impl Wake for Task {
    fn wake(self: Arc<Self>) {
        // Re-enqueue this task whenever its Reactor/Timer signals readiness!
        let _ = self.task_sender.send(Arc::clone(&self));
    }

    fn wake_by_ref(self: &Arc<Self>) {
        let _ = self.task_sender.send(Arc::clone(self));
    }
}

/// Spawner handle for pushing `async` tasks onto the `MiniExecutor`.
#[derive(Clone)]
pub struct Spawner {
    task_sender: mpsc::Sender<Arc<Task>>,
}

impl Spawner {
    pub fn spawn(&self, future: impl Future<Output = ()> + Send + 'static) {
        let task = Arc::new(Task {
            future: Mutex::new(Some(Box::pin(future))),
            task_sender: self.task_sender.clone(),
        });
        let _ = self.task_sender.send(task);
    }
}

/// Single-threaded event-driven executor: sleeps on `mpsc::Receiver::recv()` until
/// a `Task`'s `Waker::wake()` pushes it back onto the ready queue.
pub struct MiniExecutor {
    ready_queue: mpsc::Receiver<Arc<Task>>,
}

pub fn new_executor_and_spawner() -> (MiniExecutor, Spawner) {
    let (task_sender, ready_queue) = mpsc::channel();
    (MiniExecutor { ready_queue }, Spawner { task_sender })
}

impl MiniExecutor {
    pub fn run(&self) {
        while let Ok(task) = self.ready_queue.recv() {
            let mut slot = task.future.lock().expect("task mutex poisoned");
            if let Some(mut future) = slot.take() {
                let waker = Waker::from(Arc::clone(&task));
                let mut cx = Context::from_waker(&waker);
                if future.as_mut().poll(&mut cx).is_pending() {
                    *slot = Some(future);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::future_timer::{TimerFuture, YieldOnce};
    use std::time::Duration;

    #[test]
    fn executor_interleaves_concurrent_async_tasks_and_timers() {
        let (executor, spawner) = new_executor_and_spawner();
        let events = Arc::new(Mutex::new(Vec::<&'static str>::new()));

        let e1 = Arc::clone(&events);
        spawner.spawn(async move {
            e1.lock().unwrap().push("task1:start");
            TimerFuture::after(Duration::from_millis(15)).await;
            e1.lock().unwrap().push("task1:done");
        });

        let e2 = Arc::clone(&events);
        spawner.spawn(async move {
            e2.lock().unwrap().push("task2:start");
            YieldOnce::default().await;
            e2.lock().unwrap().push("task2:done");
        });

        // Drop spawner so the executor exits once all spawned tasks complete!
        drop(spawner);
        executor.run();

        let log = events.lock().unwrap().clone();
        assert_eq!(log.len(), 4);
        assert!(log.contains(&"task1:done"));
        assert!(log.contains(&"task2:done"));
        for (start, done) in [("task1:start", "task1:done"), ("task2:start", "task2:done")] {
            let start = log.iter().position(|&event| event == start).unwrap();
            let done = log.iter().position(|&event| event == done).unwrap();
            assert!(start < done);
        }
    }
}
