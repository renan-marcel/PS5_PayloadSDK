#![cfg_attr(panic = "abort", no_std)]
use ps5_samples::{entry, Args};
entry!(run);

// Scope the counter to the application environment.
use core::ffi::{c_char, CStr};
extern "C" {
    fn getenv(name: *const c_char) -> *const c_char;
    fn setenv(name: *const c_char, val: *const c_char, overwrite: i32) -> i32;
}
fn run(_: Args) -> i32 {
    let name = c"payload.counter";
    let p = unsafe { getenv(name.as_ptr()) };
    let prev = if p.is_null() {
        0
    } else {
        let Some(n) = unsafe { CStr::from_ptr(p) }
            .to_str()
            .ok()
            .and_then(|s| s.parse::<u32>().ok())
        else {
            return 1;
        };
        n
    };
    let Some(mut n) = prev.checked_add(1) else {
        return 1;
    };
    let mut digits = [0u8; 11];
    let mut pos = 10;
    loop {
        pos -= 1;
        digits[pos] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    if unsafe { setenv(name.as_ptr(), digits[pos..].as_ptr().cast(), 1) } != 0 {
        return 1;
    }
    ps5_samples::line!("payload.counter={}", prev + 1);
    0
}
