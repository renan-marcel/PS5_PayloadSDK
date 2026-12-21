#![cfg_attr(panic = "abort", no_std)]
use ps5_samples::{entry, Args};
entry!(run);

fn run(_: Args) -> i32 {
    ps5_platform::notify("Hello, world!").is_err() as i32
}
