#![cfg_attr(panic = "abort", no_std)]
use ps5_samples::{entry, Args};
entry!(run);

// Same observable result as the C sample, using libc.
extern "C" {
    fn getpid() -> i32;
}
fn run(_: Args) -> i32 {
    ps5_samples::line!("pid: {}", unsafe { getpid() });
    0
}
