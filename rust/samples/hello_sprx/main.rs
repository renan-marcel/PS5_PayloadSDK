#![cfg_attr(panic = "abort", no_std)]
use ps5_samples::{entry, Args};
entry!(run);

extern "C" {
    fn sceRandomGetRandomNumber(buf: *mut u8, size: usize) -> i32;
}
fn run(_: Args) -> i32 {
    let mut buf = [0u8; 64];
    let rc = unsafe { sceRandomGetRandomNumber(buf.as_mut_ptr(), buf.len()) };
    if rc == 0 {
        ps5_samples::hexdump(&buf)
    }
    rc
}
