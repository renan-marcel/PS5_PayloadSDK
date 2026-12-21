#![cfg_attr(not(test), no_std)]

extern crate alloc;
use core::ffi::{c_char, c_int};

#[cfg(not(test))]
#[global_allocator]
static HEAP: ps5_platform::heap::Ps5Heap = ps5_platform::heap::Ps5Heap;

mod check;
use check::message;
#[cfg_attr(not(test), no_mangle)]
pub extern "C" fn main(_: c_int, _: *mut *mut c_char, _: *mut *mut c_char) -> c_int {
    let result = message();
    let (text, valid) = match &result {
        Ok(text) if ps5_platform::heap::stats().mapped_bytes > 0 => (text.as_str(), true),
        Ok(_) => ("HEAP STATS FAIL", false),
        Err(reason) => (*reason, false),
    };
    let ok = ps5_platform::notify(text).is_ok() && valid;
    drop(result);
    ps5_platform::heap::trim();
    if ok { 0 } else { 1 }
}

#[cfg(not(test))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

#[test]
fn builds_message() {
    assert_eq!(message().as_deref(), Ok("Rust - APP HEAP OK"));
}
