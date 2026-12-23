//! Exercise the same application code that is copied to an external project.
#[path = "../../template/src/app.rs"]
mod app;
use app::{run, Error::*};

pub fn check(step: usize) -> crate::Check {
    let mut buf = [0; 96];
    let name = "Rust App";
    let data = &[10, 20, 30];
    let expected = "Rust App | N 3 | SUM 60";
    let mut delivered = false;
    let mut unexpected = |_: &str| { delivered = true; false };
    let ok = match step {
        106 => run(name, data, &mut buf, |s| s == expected).is_ok(),
        107 => run("A", &[], &mut buf, |s| s == "A | N 0 | SUM 0").is_ok(),
        108 => run("A", &[0], &mut buf, |s| s == "A | N 1 | SUM 0").is_ok(),
        109 => run("A", &[u32::MAX], &mut buf, |s| s == "A | N 1 | SUM 4294967295").is_ok(),
        110 => run(name, &[u32::MAX, 1], &mut buf, &mut unexpected) == Err(Overflow),
        111 => run("ação", data, &mut buf, |s| s == "ação | N 3 | SUM 60").is_ok(),
        112 => run("  ", data, &mut buf, &mut unexpected) == Err(InvalidName),
        113 => run("x\0y", data, &mut buf, &mut unexpected) == Err(InvalidName),
        114 => run("x\ny", data, &mut buf, &mut unexpected) == Err(InvalidName),
        115 => run(name, data, &mut buf[..expected.len()], |s| s == expected).is_ok(),
        116 => run(name, data, &mut buf[..expected.len()-1], &mut unexpected) == Err(Capacity),
        117 => run(name, data, &mut [], &mut unexpected) == Err(Capacity),
        118 => run(name, data, &mut buf, |_| false) == Err(Delivery),
        119 => run(name, data, &mut buf, |_| true).is_ok()
            && run("B", &[1], &mut buf, |s| s == "B | N 1 | SUM 1").is_ok(),
        120 => {
            let mut heap = ps5_platform::heap::try_buffer(buf.len()).map_err(|_| "PROJECT FAIL ALLOC")?;
            let address = heap.as_ptr();
            heap.fill(0xff);
            ps5_platform::heap::try_resize_buffer(&mut heap, 0).map_err(|_| "PROJECT FAIL SHRINK")?;
            ps5_platform::heap::try_resize_buffer(&mut heap, buf.len()).map_err(|_| "PROJECT FAIL REUSE")?;
            heap.as_ptr() == address && heap.iter().all(|&b| b == 0)
                && run(name, data, &mut heap, |s| s == expected).is_ok()
                && run(name, data, &mut buf, |s| s == expected).is_ok() && heap[..] == buf
        }
        _ => return Err("PROJECT FAIL STEP"),
    };
    (ok && !delivered).then_some(()).ok_or("PROJECT FAIL OUTPUT")
}
