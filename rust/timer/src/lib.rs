#![no_std]

use core::ffi::{c_char, c_int};
mod check;
use check::check;
#[no_mangle]
pub extern "C" fn main(_: c_int, _: *mut *mut c_char, _: *mut *mut c_char) -> c_int {
    let result = check();
    if ps5_platform::notify(result.err().unwrap_or("Rust - TIMER OK")).is_err() {
        return 2;
    }
    result.is_err() as c_int
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    extern "C" { fn abort() -> !; }
    unsafe { abort() }
}
