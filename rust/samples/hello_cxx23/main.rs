#![cfg_attr(panic = "abort", no_std)]
use ps5_samples::{entry, Args};
entry!(run);

use ps5_samples::line;
fn task() -> Result<(), i32> {
    use core::fmt::Write;
    let mut out = ps5_samples::Console;
    let _ = write!(out, "[+] sorted vec: ");
    ps5_samples::sorted().iter().for_each(|n| {
        let _ = write!(out, "{n} ");
    });
    line!();
    Err(1337)
}
fn worker() {
    if let Err(code) = task() {
        line!("[!] Caught exception: {code}");
    }
}
fn run(_: Args) -> i32 {
    line!("[+] Hello, libcxx!");
    ps5_platform::thread::spawn(&worker)
        .and_then(|w| w.join())
        .is_err() as i32
}
