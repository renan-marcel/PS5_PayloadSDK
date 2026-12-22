#![cfg_attr(panic = "abort", no_std)]
use ps5_samples::{entry, Args};
entry!(run);

extern "C" {
    fn getchar() -> i32;
}
fn run(_: Args) -> i32 {
    use ps5_samples::write;
    if write(b"enter name\n").is_err() {
        return 1;
    }
    let mut name = [0u8; 254];
    let mut len = 0;
    while len < name.len() {
        let c = unsafe { getchar() };
        if c < 0 {
            break;
        }
        name[len] = c as u8;
        len += 1;
        if c == 10 {
            break;
        }
    }
    let data = if len == 0 {
        &b"anonymous\n"[..]
    } else {
        &name[..len]
    };
    write(b"Hello, ").and_then(|_| write(data)).is_err() as i32
}
