#![cfg_attr(panic = "abort", no_std)]
extern "C" {
    fn printf(fmt: *const core::ffi::c_char, ...) -> i32;
}
#[no_mangle]
unsafe extern "C" fn sample_dump(buf: *const u8, len: usize) {
    for i in 0..len {
        printf(c"%02x ".as_ptr(), *buf.add(i) as u32);
        if i % 16 == 15 {
            printf(c"\n".as_ptr());
        }
    }
}
