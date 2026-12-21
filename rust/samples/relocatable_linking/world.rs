#![cfg_attr(panic = "abort", no_std)]
extern "C" {
    fn puts(s: *const core::ffi::c_char) -> i32;
}
#[no_mangle]
extern "C" fn world() {
    unsafe {
        puts(c"World!".as_ptr());
    }
}
