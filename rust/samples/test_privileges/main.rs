#![cfg_attr(panic = "abort", no_std)]
use ps5_samples::{entry, Args};
entry!(run);

// Exercise the application's ordinary permission to create and close a file.
fn run(_: Args) -> i32 {
    match ps5_platform::fs::TempFile::new().and_then(|file| file.close()) {
        Ok(()) => {
            ps5_samples::line!("Temporary file access OK");
            0
        }
        Err(e) => {
            ps5_samples::line!("Temporary file access failed: {e:?}");
            1
        }
    }
}
