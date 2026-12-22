#![cfg_attr(panic = "abort", no_std)]
extern "C" {
    fn sceRandomGetRandomNumber(buf: *mut u8, len: usize) -> i32;
}
#[no_mangle]
unsafe extern "C" fn sample_random(buf: *mut u8, len: usize) -> i32 {
    sceRandomGetRandomNumber(buf, len)
}
