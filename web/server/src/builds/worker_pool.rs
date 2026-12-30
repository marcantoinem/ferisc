//! The worker crates that are free.

use super::worker_crate::WorkerCrate;
use std::ops::Deref;
use std::sync::{Mutex, MutexGuard, PoisonError};
use tokio::sync::{Semaphore, SemaphorePermit};

/// Worker crates, each lent to one build at a time.
pub struct WorkerPool {
    /// Arrival Usage: the last given back is the first lent.
    free: Mutex<Vec<WorkerCrate>>,
    /// As many permits as there are free workers.
    slots: Semaphore,
}

/// A worker crate on loan; it goes back to the pool when dropped, even when
/// its request is dropped half way (the browser went away): the processes of
/// a build die with it.
pub struct LentWorker<'a> {
    /// Some until the drop.
    worker: Option<WorkerCrate>,
    pool: &'a WorkerPool,
    /// Given back after the worker is.
    _slot: SemaphorePermit<'a>,
}

impl WorkerPool {
    pub fn new(workers: Vec<WorkerCrate>) -> Self {
        WorkerPool {
            slots: Semaphore::new(workers.len()),
            free: Mutex::new(workers),
        }
    }

    /// A copy of every worker that is free.
    pub fn free_workers(&self) -> Vec<WorkerCrate> {
        self.lock().clone()
    }

    /// Waits for a free worker.
    ///
    /// # Panics
    ///
    /// Never: each permit has its worker, and the pool closes no semaphore.
    pub async fn lend(&self) -> LentWorker<'_> {
        let slot = self
            .slots
            .acquire()
            .await
            .expect("the semaphore stays open");
        let worker = self.lock().pop().expect("a free worker per slot");
        LentWorker {
            worker: Some(worker),
            pool: self,
            _slot: slot,
        }
    }
}

impl WorkerPool {
    /// The list is whole even after a panic: no one stops in the middle of a
    /// change.
    fn lock(&self) -> MutexGuard<'_, Vec<WorkerCrate>> {
        self.free.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Deref for LentWorker<'_> {
    type Target = WorkerCrate;

    fn deref(&self) -> &WorkerCrate {
        self.worker.as_ref().expect("a worker until the drop")
    }
}

impl Drop for LentWorker<'_> {
    fn drop(&mut self) {
        self.pool.lock().extend(self.worker.take());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use std::time::Duration;

    fn pool() -> WorkerPool {
        WorkerPool::new(vec![WorkerCrate::new(
            "/worker-0".into(),
            Path::new("/repo"),
        )])
    }

    #[tokio::test]
    async fn a_worker_is_lent_to_one_build_at_a_time() {
        let pool = pool();
        let lent = pool.lend().await;
        assert_eq!(lent.directory(), Path::new("/worker-0"));
        assert!(
            tokio::time::timeout(Duration::from_millis(10), pool.lend())
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn a_dropped_worker_is_free_again() {
        let pool = pool();
        drop(pool.lend().await);
        assert_eq!(pool.free_workers().len(), 1);
        pool.lend().await;
    }
}
