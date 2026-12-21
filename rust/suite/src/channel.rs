//! One producer, one consumer, one slot. Zero marks an empty slot.
use core::ffi::c_void;
use core::mem::MaybeUninit;
use core::ptr::{null, null_mut};
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering::*};

const MESSAGES: usize = 64;
static SLOT: AtomicUsize = AtomicUsize::new(0);
static STOP: AtomicBool = AtomicBool::new(false);

fn wait(budget: &mut usize) -> bool {
    if *budget == 0 || STOP.load(Acquire) {
        return false;
    }
    *budget -= 1;
    unsafe { ps5_sys::usleep(1000) };
    true
}

extern "C" fn produce(_: *mut c_void) -> *mut c_void {
    let mut budget = 3000;
    for value in 1..=MESSAGES {
        while SLOT.compare_exchange(0, value, Release, Relaxed).is_err() {
            if !wait(&mut budget) {
                STOP.store(true, Release);
                return null_mut();
            }
        }
    }
    null_mut()
}

fn consume() -> super::Check {
    let mut budget = 3000;
    for expected in 1..=MESSAGES {
        loop {
            match SLOT.swap(0, Acquire) {
                0 if wait(&mut budget) => continue,
                0 => return Err("CHANNEL FAIL TIMEOUT"),
                n if n == expected => break,
                _ => return Err("CHANNEL FAIL ORDER"),
            }
        }
    }
    Ok(())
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
