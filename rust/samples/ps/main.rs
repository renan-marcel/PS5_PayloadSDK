#![cfg_attr(panic = "abort", no_std)]
use ps5_samples::{entry, Args};
entry!(run);

// Report only the current process and its parent.
extern "C" {
    fn getpid() -> i32;
    fn getppid() -> i32;
    fn getuid() -> u32;
}
fn run(args: Args) -> i32 {
    let command = args.next().and_then(|s| s.to_str().ok()).unwrap_or("ps");
    ps5_samples::line!("PID\tPPID\tUID\tCommand");
    unsafe {
        ps5_samples::line!("{}\t{}\t{}\t{command}", getpid(), getppid(), getuid());
    }
    0
}
