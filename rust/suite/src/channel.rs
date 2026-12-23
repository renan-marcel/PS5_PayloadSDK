//! One producer, one consumer, one slot. Zero marks an empty slot.
use core::ffi::c_void;
use core::mem::MaybeUninit;
use core::ptr::{null, null_mut};
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering::*};

const MESSAGES: usize = 64;
static SLOT: AtomicUsize = AtomicUsize::new(0);
static STOP: AtomicBool = AtomicBool::new(false);

const LIMIT: core::time::Duration = core::time::Duration::from_secs(3);

extern "C" fn produce(_: *mut c_void) -> *mut c_void {
    let mut value = 1;
    let sent = ps5_platform::thread::wait_until(LIMIT, || {
        if STOP.load(Acquire) { return Some(false); }
        while value <= MESSAGES {
            SLOT.compare_exchange(0, value, Release, Relaxed).ok()?;
            value += 1;
        }
        Some(true)
    });
    if sent != Ok(Some(true)) { STOP.store(true, Release); }
    null_mut()
}

fn consume() -> super::Check {
    let mut expected = 1;
    ps5_platform::thread::wait_until(LIMIT, || {
        while expected <= MESSAGES {
            match SLOT.swap(0, Acquire) {
                0 if STOP.load(Acquire) => return Some(Err("CHANNEL FAIL TIMEOUT")),
                0 => return None,
                n if n == expected => expected += 1,
                _ => return Some(Err("CHANNEL FAIL ORDER")),
            }
        }
        Some(Ok(()))
    }).map_err(|_| "CHANNEL FAIL CLOCK")?.ok_or("CHANNEL FAIL TIMEOUT")?
}

pub fn check() -> super::Check {
    SLOT.store(0, Relaxed);
    STOP.store(false, Relaxed);
    let mut thread = MaybeUninit::uninit();
    // The producer uses only static atomics and never borrows the caller's stack.
    let rc = unsafe { ps5_sys::pthread_create(thread.as_mut_ptr(), null(), produce, null_mut()) };
    if rc != 0 {
        return Err("CHANNEL FAIL CREATE");
    }
    let result = consume();
    STOP.store(true, Release);
    // Join even after a failed receive. Successful creation initialized the handle.
    if unsafe { ps5_sys::pthread_join(thread.assume_init(), null_mut()) } != 0 {
        return Err("CHANNEL FAIL JOIN");
    }
    result
}
