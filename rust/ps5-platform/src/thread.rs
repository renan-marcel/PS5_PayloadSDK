//! Joinable workers with no borrowed stack state.
use core::{ffi::c_void, mem::MaybeUninit, ptr, time::Duration};
use crate::time;

/// Poll immediately, even for a zero limit. Use short spins and then sleep
/// for increasing intervals. None means the deadline elapsed. The predicate
/// must not block and can run to completion once started.
pub fn wait_until<T>(limit: Duration, mut poll: impl FnMut() -> Option<T>)
    -> Result<Option<T>, time::Error>
{
    let start = time::Instant::now()?;
    let mut spins = 1;
    let mut delay = Duration::from_micros(50);
    loop {
        if let Some(value) = poll() { return Ok(Some(value)); }
        let elapsed = start.elapsed()?;
        if elapsed >= limit { return Ok(None); }
        if spins <= 128 {
            for _ in 0..spins { core::hint::spin_loop(); }
            spins *= 2;
        } else {
            time::sleep(delay.min(limit - elapsed))?;
            delay = (delay * 2).min(Duration::from_millis(1));
        }
        if start.elapsed()? >= limit { return Ok(None); }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Create(i32),
    Join(i32),
}

/// A thread handle that can be joined exactly once. Drop waits for completion.
#[must_use]
pub struct Worker(Option<ps5_sys::Pthread>);

extern "C" fn entry<F: Fn() + Sync + 'static>(arg: *mut c_void) -> *mut c_void {
    // spawn passes a shared static F. It also remains valid if join fails.
    let f = unsafe { &*arg.cast::<F>() };
    f();
    ptr::null_mut()
}

/// Start a static function or shared static closure with default attributes.
/// The worker must return normally. Do not unwind across the C boundary.
pub fn spawn<F: Fn() + Sync + 'static>(task: &'static F) -> Result<Worker, Error> {
    let mut handle = MaybeUninit::uninit();
    let rc = unsafe {
        ps5_sys::pthread_create(
            handle.as_mut_ptr(), ptr::null(), entry::<F>,
            ptr::from_ref(task).cast_mut().cast(),
        )
    };
    if rc != 0 { return Err(Error::Create(rc)); }
    // pthread_create initialized the handle on success.
    Ok(Worker(Some(unsafe { handle.assume_init() })))
}

impl Worker {
    fn finish(&mut self) -> Result<(), Error> {
        if let Some(handle) = self.0.take() {
            let rc = unsafe { ps5_sys::pthread_join(handle, ptr::null_mut()) };
            if rc != 0 { return Err(Error::Join(rc)); }
        }
        Ok(())
    }

    /// Wait for completion and report any pthread_join error.
    pub fn join(mut self) -> Result<(), Error> { self.finish() }
}

impl Drop for Worker {
    fn drop(&mut self) { let _ = self.finish(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::sync::atomic::{AtomicUsize, Ordering::SeqCst};

    #[test]
    fn deadlines() {
        let mut calls = 0;
        assert_eq!(wait_until::<()>(Duration::ZERO, || { calls += 1; None }), Ok(None));
        assert_eq!(calls, 1);
        assert_eq!(wait_until(Duration::ZERO, || Some(42)), Ok(Some(42)));
        let start = time::Instant::now().unwrap();
        let limit = Duration::from_millis(3);
        assert_eq!(wait_until::<()>(limit, || None), Ok(None));
        assert!(start.elapsed().unwrap() >= limit);
    }

    #[test]
    fn explicit_and_implicit_join() {
        static CALLS: AtomicUsize = AtomicUsize::new(0);
        fn count() { CALLS.fetch_add(1, SeqCst); }
        let first = spawn(&count).unwrap();
        let second = spawn(&count).unwrap();
        first.join().unwrap();
        drop(second);
        assert_eq!(CALLS.load(SeqCst), 2);
    }
}
