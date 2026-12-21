#![cfg_attr(panic = "abort", no_std)]
use ps5_samples::{entry, Args};
entry!(run);

fn run(args: Args) -> i32 {
    for s in args.skip(1) {
        if ps5_samples::write(s.to_bytes())
            .and_then(|_| ps5_samples::write(b"\n"))
            .is_err()
        {
            return 1;
        }
    }
    0
}
