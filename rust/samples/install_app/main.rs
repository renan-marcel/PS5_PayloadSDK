#![cfg_attr(panic = "abort", no_std)]
use ps5_samples::{entry, Args};
entry!(run);

// Run the greeting without installing or modifying the system.
fn run(_: Args) -> i32 {
    ps5_samples::line!("Hello, world!");
    0
}
