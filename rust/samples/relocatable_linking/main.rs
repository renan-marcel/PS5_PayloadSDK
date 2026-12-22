#![cfg_attr(panic = "abort", no_std)]
use ps5_samples::{entry, Args};
entry!(run);

extern "C" {
    fn hello();
    fn world();
}
fn run(_: Args) -> i32 {
    unsafe {
        hello();
        world();
    }
    0
}
