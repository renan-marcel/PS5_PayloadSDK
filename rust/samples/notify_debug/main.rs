#![cfg_attr(panic = "abort", no_std)]
use ps5_samples::{entry, Args};
entry!(run);

use core::fmt::Write;
struct Message {
    bytes: [u8; 3074],
    len: usize,
}
impl Write for Message {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let end = self.len + s.len();
        self.bytes
            .get_mut(self.len..end)
            .ok_or(core::fmt::Error)?
            .copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}
fn run(args: Args) -> i32 {
    let mut msg = Message {
        bytes: [0; 3074],
        len: 0,
    };
    for (i, arg) in args.take(2).enumerate() {
        let Ok(s) = arg.to_str() else { return 1 };
        if write!(msg, "{}{s}", if i == 0 { "" } else { ": " }).is_err() {
            return 1;
        }
    }
    match core::str::from_utf8(&msg.bytes[..msg.len]) {
        Ok(s) => ps5_platform::notify(s).is_err() as i32,
        Err(_) => 1,
    }
}
