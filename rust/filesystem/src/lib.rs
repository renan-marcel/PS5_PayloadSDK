#![no_std]

use core::ffi::{c_char, c_int};
use ps5_platform::fs::Error;

mod check;
use check::check;
#[no_mangle]
pub extern "C" fn main(_: c_int, _: *mut *mut c_char, _: *mut *mut c_char) -> c_int {
    let result = check();
    let text = match result {
        Ok(true) => "Rust - FILESYSTEM OK",
        Ok(false) => "FS FAIL DATA",
        Err(Error::Create) => "FS FAIL CREATE",
        Err(Error::Unlink) => "FS FAIL UNLINK",
        Err(Error::Write) => "FS FAIL WRITE",
        Err(Error::Seek) => "FS FAIL SEEK",
        Err(Error::Read | Error::UnexpectedEof) => "FS FAIL READ",
        Err(Error::Close) => "FS FAIL CLOSE",
    };
    if ps5_platform::notify(text).is_err() { 2 } else if result == Ok(true) { 0 } else { 1 }
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    extern "C" { fn abort() -> !; }
    unsafe { abort() }
}
