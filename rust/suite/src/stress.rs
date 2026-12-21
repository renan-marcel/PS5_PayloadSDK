use super::{batch, interop, memory, Check, LIVE};
use core::ffi::c_void;
use core::mem::MaybeUninit;
use core::ptr::{null, null_mut};
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use ps5_platform::{fs::TempFile, time};

const WORKERS: usize = 4;
const ITERATIONS: usize = 256;
static READY: AtomicUsize = AtomicUsize::new(0);
static GO: AtomicBool = AtomicBool::new(false);
static TOTAL: AtomicUsize = AtomicUsize::new(0);
static FAILED: AtomicUsize = AtomicUsize::new(0);

fn heap_stress() -> Check {
    for _ in 0..128 {
        memory::fragmentation()?;
        memory::resize()?;
        if LIVE.load(SeqCst) != 0 {
            return Err("HEAP STRESS FAIL FREE");
        }
    }
    Ok(())
}

fn file_stress() -> Check {
    const SIZE: usize = 4096;
    const BLOCKS: usize = 64;
    let mut buf = [0u8; SIZE];
    for pass in 0..4 {
        let mut file = TempFile::new().map_err(|_| "FILE STRESS FAIL CREATE")?;
        for block in 0..BLOCKS {
            let tag = (pass * BLOCKS + block) as u8;
            for (i, byte) in buf.iter_mut().enumerate() {
                *byte = tag.wrapping_add(i as u8);
            }
            file.write_all(&buf).map_err(|_| "FILE STRESS FAIL WRITE")?;
        }
        if file.seek_end() != Ok((SIZE * BLOCKS) as u64) {
            return Err("FILE STRESS FAIL SIZE");
        }
        for block in (0..BLOCKS).rev() {
            file.seek_to((block * SIZE) as u64).map_err(|_| "FILE STRESS FAIL SEEK")?;
            let mut n = 0;
            while n < SIZE {
                let read = file.read(&mut buf[n..]).map_err(|_| "FILE STRESS FAIL READ")?;
                if read == 0 { return Err("FILE STRESS FAIL SHORT"); }
                n += read;
            }
            let tag = (pass * BLOCKS + block) as u8;
            if buf.iter().enumerate().any(|(i, &v)| v != tag.wrapping_add(i as u8)) {
                return Err("FILE STRESS FAIL DATA");
            }
        }
        file.close().map_err(|_| "FILE STRESS FAIL CLOSE")?;
    }
    Ok(())
}

fn wait_for_start() {
    READY.fetch_add(1, SeqCst);
    while !GO.load(SeqCst) {
        unsafe { ps5_sys::usleep(1000) };
    }
}

extern "C" fn worker(_: *mut c_void) -> *mut c_void {
    wait_for_start();
    for _ in 0..ITERATIONS {
        if batch::check(31).is_err() {
            FAILED.store(31, SeqCst);
            break;
        }
        TOTAL.fetch_add(1, SeqCst);
    }
    null_mut()
}

extern "C" fn integrated(_: *mut c_void) -> *mut c_void {
    wait_for_start();
    for _ in 0..4 {
        for step in [27, 31, 41, 46, 47, 54, 56] {
            let result = if step <= 41 { batch::check(step) } else { interop::check(step) };
            if result.is_err() {
                FAILED.store(step, SeqCst);
                return null_mut();
            }
        }
        TOTAL.fetch_add(1, SeqCst);
    }
    null_mut()
}

fn round(run: extern "C" fn(*mut c_void) -> *mut c_void, iterations: usize) -> Check {
    // Only main calls round, and all previous workers have been joined.
    GO.store(false, SeqCst);
    READY.store(0, SeqCst);
    TOTAL.store(0, SeqCst);
    FAILED.store(0, SeqCst);
    let mut handles = [MaybeUninit::uninit(); WORKERS];
    let mut started = 0;
    for handle in &mut handles {
        if unsafe { ps5_sys::pthread_create(handle.as_mut_ptr(), null(), run, null_mut()) } != 0 {
            break;
        }
        started += 1;
    }
    for _ in 0..3000 {
        if READY.load(SeqCst) == started { break; }
        unsafe { ps5_sys::usleep(1000) };
    }
    let ready = READY.load(SeqCst);
    GO.store(true, SeqCst);
    let mut joined = true;
    for handle in &handles[..started] {
        // Only the prefix initialized by successful creates is joined.
        joined &= unsafe { ps5_sys::pthread_join(handle.assume_init(), null_mut()) } == 0;
    }
    if !joined { return Err("STRESS FAIL JOIN"); }
    if started != WORKERS { return Err("STRESS FAIL CREATE"); }
    if ready != WORKERS { return Err("STRESS FAIL READY"); }
    match FAILED.load(SeqCst) {
        0 => {}
        27 | 31 => return Err("STRESS FAIL TEXT"),
        41 => return Err("STRESS FAIL MATH"),
        46 => return Err("STRESS FAIL FILE"),
        47 => return Err("STRESS FAIL CLOCK"),
        _ => return Err("STRESS FAIL FFI"),
    }
    if LIVE.load(SeqCst) != 0 { return Err("STRESS FAIL FREE"); }
    (TOTAL.load(SeqCst) == WORKERS * iterations).then_some(()).ok_or("STRESS FAIL COUNT")
}

pub fn check(step: usize) -> Check {
    match step {
        57 => heap_stress(),
        58 => {
            for _ in 0..8 { round(worker, ITERATIONS)?; }
            Ok(())
        }
        59 => file_stress(),
        60 => {
            let start = time::monotonic().map_err(|_| "STRESS FAIL CLOCK")?;
            round(integrated, 4)?;
            let end = time::monotonic().map_err(|_| "STRESS FAIL CLOCK")?;
            (end >= start).then_some(()).ok_or("STRESS FAIL TIME")
        }
        _ => Err("UNKNOWN STEP"),
    }
}
