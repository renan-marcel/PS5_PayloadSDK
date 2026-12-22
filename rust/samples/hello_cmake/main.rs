#![cfg_attr(panic = "abort", no_std)]
use ps5_samples::{entry, Args};
entry!(run);

extern "C" {
    fn getpid() -> i32;
}
fn run(_: Args) -> i32 {
    ps5_samples::line!("cmake, pid {} says hello!", unsafe { getpid() });
    0
}
