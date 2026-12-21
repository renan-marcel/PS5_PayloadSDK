#![cfg_attr(panic = "abort", no_std)]
extern "C" {
    fn printf(fmt: *const core::ffi::c_char, ...) -> i32;
}
#[no_mangle]
extern "C" fn hello() {
    unsafe {
        printf(c"Hello ".as_ptr());
    }
}
