#![cfg_attr(panic = "abort", no_std)]
use ps5_samples::{entry, Args};
entry!(run);

extern "C" {
    fn sample_random_dump() -> i32;
}
fn run(_: Args) -> i32 {
    unsafe { sample_random_dump() }
}
