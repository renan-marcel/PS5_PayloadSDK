#![no_std]

extern crate alloc;
use core::ffi::{c_char, c_int};

#[global_allocator]
static HEAP: ps5_platform::heap::Ps5Heap = ps5_platform::heap::Ps5Heap;

mod check;
use check::check;
#[no_mangle]
pub extern "C" fn main(_: c_int, _: *mut *mut c_char, _: *mut *mut c_char) -> c_int {
    let result = check();
    let text = result.err().unwrap_or("Rust - THREADS OK");
    if ps5_platform::notify(text).is_err() { 2 } else if result.is_ok() { 0 } else { 1 }
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    extern "C" { fn abort() -> !; }
    unsafe { abort() }
}
