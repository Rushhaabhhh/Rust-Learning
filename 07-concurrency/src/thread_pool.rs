//! Reusable fixed-size work-queue `ThreadPool` with panic isolation (`catch_unwind`)
//! and queue draining on shutdown.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

pub struct ThreadPool {
    workers: Vec<Option<thread::JoinHandle<()>>>,
    sender: Option<mpsc::Sender<Job>>,
}

impl ThreadPool {
    pub fn new(size: usize) -> Result<Self, &'static str> {
        if size == 0 {
            return Err("thread pool size must be greater than 0");
        }
        let (tx, rx) = mpsc::channel::<Job>();
        let shared_rx = Arc::new(Mutex::new(rx));
        let mut workers = Vec::with_capacity(size);

        for _ in 0..size {
            let rx_clone = Arc::clone(&shared_rx);
            let handle = thread::spawn(move || loop {
                let job = {
                    let guard = rx_clone.lock().expect("pool receiver mutex poisoned");
                    guard.recv()
                };
                match job {
                    Ok(task) => {
                        // Isolate panicking jobs so worker threads stay healthy!
                        let _ = catch_unwind(AssertUnwindSafe(task));
                    }
                    Err(_) => break, // Channel closed -> graceful shutdown
                }
            });
            workers.push(Some(handle));
        }

        Ok(Self {
            workers,
            sender: Some(tx),
        })
    }

    pub fn execute<F>(&self, f: F) -> Result<(), &'static str>
    where
        F: FnOnce() + Send + 'static,
    {
        let tx = self.sender.as_ref().ok_or("thread pool is shutting down")?;
        tx.send(Box::new(f)).map_err(|_| "failed to enqueue job")
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        // Drop sender first so waiting workers receive `Err` and exit their loops.
        drop(self.sender.take());
        let current = thread::current().id();
        if self
            .workers
            .iter()
            .flatten()
            .any(|worker| worker.thread().id() == current)
        {
            // The current job must finish before its worker can exit.
            // Detaching here lets the closed queue drain without joining from a worker.
            return;
        }
        for handle in &mut self.workers {
            if let Some(h) = handle.take() {
                let _ = h.join();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn last_pool_owner_can_be_dropped_inside_a_worker() {
        let pool = Arc::new(ThreadPool::new(1).unwrap());
        let (start, proceed) = mpsc::channel();
        let (done, finished) = mpsc::channel();
        let owner = Arc::clone(&pool);
        pool.execute(move || {
            proceed.recv().unwrap();
            drop(owner);
            done.send(()).unwrap();
        })
        .unwrap();
        drop(pool);
        start.send(()).unwrap();
        finished
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap();
    }

    #[test]
    fn thread_pool_runs_jobs_and_survives_panicking_task() {
        assert!(ThreadPool::new(0).is_err());

        let pool = ThreadPool::new(2).unwrap();
        let completed = Arc::new(AtomicUsize::new(0));

        // Enqueue a panicking job first to verify worker survival
        pool.execute(|| panic!("simulated task crash")).unwrap();

        for _ in 0..20 {
            let c = Arc::clone(&completed);
            pool.execute(move || {
                c.fetch_add(1, Ordering::SeqCst);
            })
            .unwrap();
        }

        // Dropping the pool joins all workers, guaranteeing every enqueued job completed.
        drop(pool);
        assert_eq!(completed.load(Ordering::SeqCst), 20);
    }
}
