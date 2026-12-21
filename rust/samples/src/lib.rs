#![cfg_attr(panic = "abort", no_std)]

use core::{
    ffi::{c_char, CStr},
    fmt::{self, Write},
};

#[cfg(all(not(test), panic = "abort"))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

// The CRT owns the argument strings until main returns. Closure scope prevents
// the iterator or borrowed strings from escaping into a worker.
pub type Args<'a> = &'a mut dyn Iterator<Item = &'a CStr>;

/// # Safety
/// argv must contain argc readable, NUL-terminated strings for the entire call.
pub unsafe fn dispatch(argc: i32, argv: *const *const c_char, run: fn(Args<'_>) -> i32) -> i32 {
    if argc < 0 || (argc > 0 && argv.is_null()) {
        return 1;
    }
    let mut args = (0..argc).map_while(|i| {
        let p = unsafe { *argv.add(i as usize) };
        if p.is_null() {
            None
        } else {
            Some(unsafe { CStr::from_ptr(p) })
        }
    });
    run(&mut args)
}

#[macro_export]
macro_rules! entry {
    ($run:path) => {
        #[no_mangle]
        unsafe extern "C" fn main(
            argc: i32,
            argv: *const *const core::ffi::c_char,
            _env: *const *const core::ffi::c_char,
        ) -> i32 {
            unsafe { $crate::dispatch(argc, argv, $run) }
        }
    };
}

pub fn write(mut bytes: &[u8]) -> fmt::Result {
    extern "C" {
        fn write(fd: i32, data: *const u8, len: usize) -> isize;
    }
    while !bytes.is_empty() {
        let n = unsafe { write(1, bytes.as_ptr(), bytes.len()) };
        if n <= 0 || n as usize > bytes.len() {
            return Err(fmt::Error);
        }
        bytes = &bytes[n as usize..];
    }
    Ok(())
}

pub struct Console;
impl Write for Console {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        write(s.as_bytes())
    }
}
#[macro_export]
macro_rules! line {
    ($($arg:tt)*) => {{
        use core::fmt::Write as _;
        let _=writeln!($crate::Console,$($arg)*);
    }};
}

pub fn hexdump(bytes: &[u8]) {
    for row in bytes.chunks(16) {
        for b in row {
            let _ = write!(Console, "{b:02x} ");
        }
        line!();
    }
}

pub fn web_url(url: &CStr) -> bool {
    let b = url.to_bytes();
    let Some(rest) = b
        .strip_prefix(b"https://")
        .or_else(|| b.strip_prefix(b"http://"))
    else {
        return false;
    };
    !rest.is_empty() && !rest.starts_with(b"/") && rest.iter().all(|x| *x > 32 && *x != 127)
}

pub fn sorted() -> [i32; 5] {
    let mut v = [4, 2, 3, 1, 5];
    v.sort_unstable();
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arguments() {
        let args = [c"app".as_ptr(), c"Renan".as_ptr()];
        assert_eq!(
            unsafe {
                dispatch(2, args.as_ptr(), |it| {
                    assert_eq!(it.nth(1), Some(c"Renan"));
                    0
                })
            },
            0
        );
        assert_eq!(
            unsafe { dispatch(0, core::ptr::null(), |it| it.count() as i32) },
            0
        );
    }
    #[test]
    fn ordering() {
        assert_eq!(sorted(), [1, 2, 3, 4, 5]);
    }
    #[test]
    fn urls() {
        assert!(web_url(c"https://example.org/"));
        assert!(!web_url(c"file:///example"));
        assert!(!web_url(c"http:///"));
    }
}
