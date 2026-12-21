#![cfg_attr(panic = "abort", no_std)]
use ps5_samples::{entry, Args};
entry!(run);

use core::{ffi::c_void, ptr::null_mut};
use ps5_samples::line;
#[repr(C)]
struct Options {
    user_id: i32,
    sample_rate: u32,
    frames_per_read: u32,
    queue_frames: u32,
}
#[derive(Default)]
#[repr(C)]
struct Stats {
    captured: u64,
    delivered: u64,
    dropped: u64,
    rate: u32,
    frames_per_read: u32,
    silent: i32,
    error: i32,
}

extern "C" {
    fn sceUserServiceInitialize(p: *mut c_void) -> i32;
    fn sceUserServiceTerminate() -> i32;
    fn sceUserServiceGetInitialUser(id: *mut i32) -> i32;
    fn sceUserServiceGetForegroundUser(id: *mut i32) -> i32;
    fn sceUserServiceGetLoginUserIdList(ids: *mut [i32; 4]) -> i32;
    fn ps5_microphone_open(out: *mut *mut c_void, options: *const Options) -> i32;
    fn ps5_microphone_read(mic: *mut c_void, out: *mut i16, frames: usize, timeout_ms: u32) -> i32;
    fn ps5_microphone_get_stats(mic: *mut c_void, stats: *mut Stats);
    fn ps5_microphone_close(mic: *mut c_void);
}
struct Mic(*mut c_void);
impl Drop for Mic {
    fn drop(&mut self) {
        unsafe { ps5_microphone_close(self.0) }
    }
}

fn user() -> Option<i32> {
    let mut id = -1;
    unsafe {
        if sceUserServiceGetInitialUser(&mut id) == 0 && id >= 0 {
            return Some(id);
        }
        if sceUserServiceGetForegroundUser(&mut id) == 0 && id >= 0 {
            return Some(id);
        }
        let mut ids = [-1; 4];
        if sceUserServiceGetLoginUserIdList(&mut ids) == 0 {
            return ids.into_iter().find(|&i| i >= 0 && i != 255);
        }
    }
    None
}
fn capture(user_id: i32) -> Result<(), i32> {
    let options = Options {
        user_id,
        sample_rate: 0,
        frames_per_read: 256,
        queue_frames: 4096,
    };
    let mut p = null_mut();
    let rc = unsafe { ps5_microphone_open(&mut p, &options) };
    if rc != 0 || p.is_null() {
        return Err(rc);
    }
    let mic = Mic(p);
    let mut stats = Stats::default();
    unsafe {
        ps5_microphone_get_stats(mic.0, &mut stats);
    }
    if stats.rate == 0 {
        return Err(-1);
    }
    let mut frames = [0i16; 256];
    let (mut count, mut peak, mut energy, mut second) = (0, 0, 0u64, 0);
    while second < 30 {
        let n = unsafe { ps5_microphone_read(mic.0, frames.as_mut_ptr(), frames.len(), 1000) };
        if n <= 0 {
            return Err(n);
        }
        for &value in frames.get(..n as usize).ok_or(-1)? {
            let magnitude = value.unsigned_abs() as u64;
            peak = peak.max(magnitude);
            energy += magnitude * magnitude;
            count += 1;
            if count == stats.rate {
                second += 1;
                unsafe {
                    ps5_microphone_get_stats(mic.0, &mut stats);
                }
                line!(
                    "second={second} frames={} peak={peak} mean-square={} silent=0x{:x} dropped={}",
                    stats.delivered,
                    energy / count as u64,
                    stats.silent,
                    stats.dropped
                );
                (count, peak, energy) = (0, 0, 0);
                if second == 30 {
                    break;
                }
            }
        }
    }
    line!(
        "Capture complete: captured={} delivered={} dropped={}",
        stats.captured,
        stats.delivered,
        stats.dropped
    );
    Ok(())
}
fn run(_: Args) -> i32 {
    let owned = unsafe { sceUserServiceInitialize(null_mut()) } == 0;
    let result = user().ok_or(-1).and_then(capture);
    if owned {
        unsafe {
            sceUserServiceTerminate();
        }
    }
    if let Err(code) = result {
        line!("Microphone error or timeout: {code}");
        return 1;
    }
    0
}
