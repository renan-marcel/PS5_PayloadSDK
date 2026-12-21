//! Fixed-capacity FIFO for machine words. No heap or borrowed messages.
use crate::time::{self, Instant};
use core::{sync::atomic::{AtomicBool, AtomicUsize, Ordering::*}, time::Duration};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Busy,
    Empty,
    Full,
    Closed,
    Timeout,
    Clock(time::Error),
}

/// Concurrent producers and consumers share one short, nonblocking gate.
/// Capacity must be positive. Closing prevents sends but allows draining.
pub struct Channel<const N: usize> {
    gate: AtomicBool,
    closed: AtomicBool,
    head: AtomicUsize,
    len: AtomicUsize,
    slots: [AtomicUsize; N],
}

impl<const N: usize> Channel<N> {
    pub const fn new() -> Self {
        assert!(N > 0);
        Self {
            gate: AtomicBool::new(false),
            closed: AtomicBool::new(false),
            head: AtomicUsize::new(0),
            len: AtomicUsize::new(0),
            slots: [const { AtomicUsize::new(0) }; N],
        }
    }

    // Acquire/release on the gate publishes the complete state transition.
    fn access<T>(&self, op: impl FnOnce() -> Result<T, Error>) -> Result<T, Error> {
        self.gate.compare_exchange(false, true, Acquire, Relaxed).map_err(|_| Error::Busy)?;
        let result = op();
        self.gate.store(false, Release);
        result
    }

    pub fn try_send(&self, value: usize) -> Result<(), Error> {
        self.access(|| {
            if self.closed.load(Relaxed) { return Err(Error::Closed); }
            let len = self.len.load(Relaxed);
            if len == N { return Err(Error::Full); }
            self.slots[(self.head.load(Relaxed) + len) % N].store(value, Relaxed);
            self.len.store(len + 1, Relaxed);
            Ok(())
        })
    }

    pub fn try_recv(&self) -> Result<usize, Error> {
        self.access(|| {
            let len = self.len.load(Relaxed);
            if len == 0 {
                return Err(if self.closed.load(Relaxed) { Error::Closed } else { Error::Empty });
            }
            let head = self.head.load(Relaxed);
            self.head.store((head + 1) % N, Relaxed);
            self.len.store(len - 1, Relaxed);
            Ok(self.slots[head].load(Relaxed))
        })
    }

    /// Idempotent. Retry on Busy if another operation holds the gate.
    pub fn try_close(&self) -> Result<(), Error> {
        self.access(|| { self.closed.store(true, Relaxed); Ok(()) })
    }

    /// Try immediately, then poll at intervals of at most one millisecond.
    pub fn send_timeout(&self, value: usize, limit: Duration) -> Result<(), Error> {
        retry(limit, || self.try_send(value))
    }

    /// Try immediately, then poll until a message, closure or timeout.
    pub fn recv_timeout(&self, limit: Duration) -> Result<usize, Error> {
        retry(limit, || self.try_recv())
    }
}

impl<const N: usize> Default for Channel<N> {
    fn default() -> Self { Self::new() }
}

fn retry<T>(limit: Duration, op: impl Fn() -> Result<T, Error>) -> Result<T, Error> {
    let start = Instant::now().map_err(Error::Clock)?;
    loop {
        match op() {
            Err(Error::Busy | Error::Empty | Error::Full) => {}
            result => return result,
        }
        let elapsed = start.elapsed().map_err(Error::Clock)?;
        if elapsed >= limit { return Err(Error::Timeout); }
        time::sleep((limit - elapsed).min(Duration::from_millis(1))).map_err(Error::Clock)?;
        if start.elapsed().map_err(Error::Clock)? >= limit { return Err(Error::Timeout); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contention_and_deadline() {
        let q = Channel::<1>::new();
        q.gate.store(true, Relaxed);
        assert_eq!(q.try_close(), Err(Error::Busy));
        assert_eq!(q.send_timeout(1, Duration::ZERO), Err(Error::Timeout));
        q.gate.store(false, Release);
        assert_eq!(q.send_timeout(0, Duration::ZERO), Ok(()));
        assert_eq!(q.recv_timeout(Duration::ZERO), Ok(0));
    }

    #[test]
    fn wrap_and_drain() {
        let q = Channel::<2>::new();
        q.try_send(1).unwrap();
        q.try_send(2).unwrap();
        assert_eq!(q.try_send(3), Err(Error::Full));
        assert_eq!(q.try_recv(), Ok(1));
        q.try_send(3).unwrap();
        q.try_close().unwrap();
        assert_eq!(q.try_send(4), Err(Error::Closed));
        assert_eq!(q.try_recv(), Ok(2));
        assert_eq!(q.try_recv(), Ok(3));
        assert_eq!(q.try_recv(), Err(Error::Closed));
    }
}
