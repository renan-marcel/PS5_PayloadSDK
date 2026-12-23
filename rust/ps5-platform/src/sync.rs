//! Nonblocking primitives. No scheduler, fairness or poisoning assumptions.
use crate::{thread, time};
use core::time::Duration;
use core::{
    cell::UnsafeCell,
    marker::PhantomData,
    ops::{Deref, DerefMut},
    sync::atomic::{AtomicUsize, Ordering::{Acquire, Release, AcqRel, Relaxed}},
};

const WRITER: usize = usize::MAX;

pub struct RwLock<T> {
    state: AtomicUsize,
    data: UnsafeCell<T>,
}

// Readers may share &T. Writers may move T between threads.
unsafe impl<T: Send + Sync> Sync for RwLock<T> {}

pub struct ReadGuard<'a, T>(&'a RwLock<T>);
pub struct WriteGuard<'a, T>(&'a RwLock<T>, PhantomData<*mut ()>);

impl<T> RwLock<T> {
    pub const fn new(value: T) -> Self {
        Self { state: AtomicUsize::new(0), data: UnsafeCell::new(value) }
    }

    pub fn try_read(&self) -> Option<ReadGuard<'_, T>> {
        self.state.fetch_update(Acquire, Relaxed, |n| {
            if n < WRITER - 1 { Some(n + 1) } else { None }
        }).ok()?;
        Some(ReadGuard(self))
    }

    pub fn try_write(&self) -> Option<WriteGuard<'_, T>> {
        if self.state.load(Relaxed) != 0 { return None; }
        self.state.compare_exchange(0, WRITER, Acquire, Relaxed).ok()?;
        Some(WriteGuard(self, PhantomData))
    }
}

impl<T> Deref for ReadGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        // The reader count prevents exclusive access for this borrow.
        unsafe { &*self.0.data.get() }
    }
}

impl<T> Drop for ReadGuard<'_, T> {
    fn drop(&mut self) { self.0.state.fetch_sub(1, Release); }
}

impl<T> Deref for WriteGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        // Only the unique writer can access the value.
        unsafe { &*self.0.data.get() }
    }
}

impl<T> DerefMut for WriteGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // WRITER excludes all other guards until Drop.
        unsafe { &mut *self.0.data.get() }
    }
}

impl<T> Drop for WriteGuard<'_, T> {
    fn drop(&mut self) { self.0.state.store(0, Release); }
}

pub struct Mutex<T>(RwLock<T>);

// Only non-transferable exclusive guards escape this wrapper.
unsafe impl<T: Send> Sync for Mutex<T> {}

impl<T> Mutex<T> {
    pub const fn new(value: T) -> Self { Self(RwLock::new(value)) }

    /// None if no exclusive guard could be acquired by the deadline.
    pub fn lock_timeout(&self, limit: Duration) -> Result<Option<WriteGuard<'_, T>>, time::Error> {
        thread::wait_until(limit, || self.try_lock())
    }

    pub fn try_lock(&self) -> Option<WriteGuard<'_, T>> { self.0.try_write() }
}

pub struct Semaphore(AtomicUsize);
#[must_use]
pub struct Permit<'a>(&'a Semaphore);

impl Semaphore {
    pub const fn new(capacity: usize) -> Self { Self(AtomicUsize::new(capacity)) }

    /// Try immediately and retry with bounded waits until a permit is available.
    pub fn acquire_timeout(&self, limit: Duration) -> Result<Option<Permit<'_>>, time::Error> {
        thread::wait_until(limit, || self.try_acquire())
    }

    pub fn try_acquire(&self) -> Option<Permit<'_>> {
        self.0.fetch_update(Acquire, Relaxed, |n| n.checked_sub(1)).ok()?;
        Some(Permit(self))
    }
}

impl Drop for Permit<'_> {
    fn drop(&mut self) { self.0.0.fetch_add(1, Release); }
}

/// Polling condition variable. Take a snapshot before checking the predicate
/// under the mutex. Release it before waiting, then reacquire and recheck.
pub struct Condvar(AtomicUsize);

impl Condvar {
    pub const fn new() -> Self { Self(AtomicUsize::new(0)) }

    pub fn snapshot(&self) -> usize { self.0.load(Acquire) }

    pub fn notify_all(&self) { self.0.fetch_add(1, Release); }

    /// Release the mutex before waiting. Recheck the predicate after waking.
    pub fn wait_changed_timeout(&self, snapshot: usize, limit: Duration) -> Result<bool, time::Error> {
        thread::wait_until(limit, || (self.snapshot() != snapshot).then_some(()))
            .map(|v| v.is_some())
    }

    /// Returns false after the spin budget expires. Counter wraps at usize::MAX.
    pub fn wait_changed(&self, snapshot: usize, spins: usize) -> bool {
        for _ in 0..spins {
            if self.snapshot() != snapshot { return true; }
            core::hint::spin_loop();
        }
        self.snapshot() != snapshot
    }
}

/// Single-use barrier. Each participant must arrive once, then poll is_ready.
pub struct Barrier(AtomicUsize);

impl Barrier {
    pub const fn new(participants: usize) -> Self { Self(AtomicUsize::new(participants)) }

    /// None for excess arrivals, Some(true) for the last participant.
    pub fn arrive(&self) -> Option<bool> {
        self.0.fetch_update(AcqRel, Acquire, |n| n.checked_sub(1)).ok().map(|n| n == 1)
    }

    /// Wait without registering another arrival. Timeout does not reset the barrier.
    pub fn wait_ready_timeout(&self, limit: Duration) -> Result<bool, time::Error> {
        thread::wait_until(limit, || self.is_ready().then_some(())).map(|v| v.is_some())
    }

    pub fn is_ready(&self) -> bool { self.0.load(Acquire) == 0 }
}

pub struct Once(AtomicUsize);

impl Once {
    pub const fn new() -> Self { Self(AtomicUsize::new(0)) }

    /// False if another call started. A panic leaves initialization incomplete.
    pub fn try_call_once(&self, init: impl FnOnce()) -> bool {
        if self.0.compare_exchange(0, 1, Acquire, Relaxed).is_err() { return false; }
        init();
        self.0.store(2, Release);
        true
    }

    pub fn is_completed(&self) -> bool { self.0.load(Acquire) == 2 }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;

    #[test]
    fn publish_across_threads() {
        let cv = Condvar::new();
        let ticket = cv.snapshot();
        let barrier = Barrier::new(2);
        let sem = Semaphore::new(1);
        let rw = RwLock::new(0);
        std::thread::scope(|scope| {
            let permit = sem.try_acquire().unwrap();
            let reader = rw.try_read().unwrap();
            assert_eq!(barrier.arrive(), Some(false));
            scope.spawn(|| {
                assert!(sem.try_acquire().is_none());
                assert!(rw.try_write().is_none());
                assert_eq!(*rw.try_read().unwrap(), 0);
                assert_eq!(barrier.arrive(), Some(true));
                cv.notify_all();
            }).join().unwrap();
            assert!(cv.wait_changed(ticket, 0));
            assert!(barrier.is_ready());
            drop(reader);
            drop(permit);
        });
        assert!(sem.try_acquire().is_some());
        assert!(rw.try_write().is_some());
    }

    #[test]
    fn bounded_handoff() {
        let lock = Mutex::new(5);
        let sem = Semaphore::new(1);
        let cv = Condvar::new();
        let ticket = cv.snapshot();
        let ready = Barrier::new(1);
        let short = Duration::from_millis(2);
        let limit = Duration::from_secs(2);
        let guard = lock.try_lock().unwrap();
        let permit = sem.try_acquire().unwrap();
        assert!(lock.lock_timeout(short).unwrap().is_none());
        assert!(sem.acquire_timeout(Duration::ZERO).unwrap().is_none());
        assert!(!cv.wait_changed_timeout(ticket, short).unwrap());
        assert!(!ready.wait_ready_timeout(short).unwrap());
        std::thread::scope(|scope| {
            scope.spawn(|| {
                assert_eq!(ready.arrive(), Some(true));
                assert!(cv.wait_changed_timeout(ticket, limit).unwrap());
                let _permit = sem.acquire_timeout(limit).unwrap().unwrap();
                assert_eq!(*lock.lock_timeout(limit).unwrap().unwrap(), 5);
            });
            assert!(ready.wait_ready_timeout(limit).unwrap());
            drop(permit);
            drop(guard);
            cv.notify_all();
        });
        assert!(ready.is_ready());
    }

    #[test]
    fn contend() {
        let lock = Mutex::new(0);
        let once = Once::new();
        let calls = AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    once.try_call_once(|| { calls.fetch_add(1, Relaxed); });
                    for _ in 0..500 {
                        loop {
                            if let Some(mut n) = lock.try_lock() {
                                *n += 1;
                                break;
                            }
                            std::thread::yield_now();
                        }
                    }
                });
            }
        });
        assert_eq!(calls.load(Relaxed), 1);
        assert_eq!(*lock.try_lock().unwrap(), 2000);
    }
}
