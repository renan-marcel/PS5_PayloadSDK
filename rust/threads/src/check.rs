use alloc::vec::Vec;
use core::ffi::c_void;
use core::mem::MaybeUninit;
use core::ptr::{null, null_mut};
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
const WORKERS: usize = 2;
const STEPS: usize = 1024;
static READY: AtomicUsize = AtomicUsize::new(0);
static START: AtomicBool = AtomicBool::new(false);
static ALLOC_FAILED: AtomicBool = AtomicBool::new(false);
static COUNT: AtomicUsize = AtomicUsize::new(0);
static SUM: AtomicUsize = AtomicUsize::new(0);

extern "C" fn worker(_: *mut c_void) -> *mut c_void {
    let mut values = Vec::new();
    if values.try_reserve_exact(STEPS).is_err() {
        ALLOC_FAILED.store(true, SeqCst);
        return null_mut();
    }
    READY.fetch_add(1, SeqCst);
    while !START.load(SeqCst) {
        unsafe { ps5_sys::usleep(1000) };
    }
    for _ in 0..STEPS {
        values.push(COUNT.fetch_add(1, SeqCst));
    }
    SUM.fetch_add(values.iter().sum::<usize>(), SeqCst);
    null_mut()
}

pub fn check() -> Result<(), &'static str> {
    let mut handles = [MaybeUninit::<ps5_sys::Pthread>::uninit(); WORKERS];
    let mut started = 0;
    for handle in &mut handles {
        // Default attributes, static worker state and no borrowed argument.
        let rc = unsafe { ps5_sys::pthread_create(handle.as_mut_ptr(), null(), worker, null_mut()) };
        if rc != 0 {
            break;
        }
        started += 1;
    }
    for _ in 0..3000 {
        if started != WORKERS || READY.load(SeqCst) == WORKERS || ALLOC_FAILED.load(SeqCst) {
            break;
        }
        unsafe { ps5_sys::usleep(1000) };
    }
    let ready = READY.load(SeqCst);
    // Release already-created workers even if a later creation or allocation failed.
    START.store(true, SeqCst);
    let mut joined = true;
    for handle in &handles[..started] {
        // Only successful calls initialized handles in this prefix.
        joined &= unsafe { ps5_sys::pthread_join(handle.assume_init(), null_mut()) } == 0;
    }
    let total = WORKERS * STEPS;
    if !joined {
        Err("THREADS FAIL JOIN")
    } else if started != WORKERS {
        Err("THREADS FAIL CREATE")
    } else if ALLOC_FAILED.load(SeqCst) {
        Err("THREADS FAIL HEAP")
    } else if ready != WORKERS {
        Err("THREADS FAIL READY")
    } else if COUNT.load(SeqCst) != total || SUM.load(SeqCst) != total * (total - 1) / 2 {
        Err("THREADS FAIL COUNT")
    } else {
        Ok(())
    }
}
