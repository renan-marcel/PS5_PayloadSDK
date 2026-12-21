#![cfg_attr(not(test), no_std)]
pub mod samples;

#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn main(
    _: i32, _: *mut *mut core::ffi::c_char, _: *mut *mut core::ffi::c_char,
) -> i32 {
    match samples::run(20, |s| ps5_platform::notify(s).is_ok()) {
        Ok(()) => 0,
        Err(reason) => {
            let _ = ps5_platform::notify(reason);
            1
        }
    }
}

#[cfg(not(test))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    extern "C" { fn abort() -> !; }
    unsafe { abort() }
}
