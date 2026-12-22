#![cfg_attr(panic = "abort", no_std)]
extern "C" {
    fn sample_random(buf: *mut u8, len: usize) -> i32;
    fn sample_dump(buf: *const u8, len: usize);
}
#[no_mangle]
unsafe extern "C" fn sample_random_dump() -> i32 {
    let mut buf = [0u8; 64];
    let rc = sample_random(buf.as_mut_ptr(), buf.len());
    if rc == 0 {
        sample_dump(buf.as_ptr(), buf.len());
    }
    rc
}
