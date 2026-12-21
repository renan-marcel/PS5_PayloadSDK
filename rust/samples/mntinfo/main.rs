#![cfg_attr(panic = "abort", no_std)]
use ps5_samples::{entry, Args};
entry!(run);

use core::ffi::{c_char, c_void, CStr};
extern "C" {
    fn mounts(table: *mut *const c_void) -> i32;
    fn mount_fields(
        table: *const c_void,
        i: i32,
        from: *mut *const c_char,
        to: *mut *const c_char,
        kind: *mut *const c_char,
    ) -> u64;
}
fn run(_: Args) -> i32 {
    let mut table = core::ptr::null();
    let count = unsafe { mounts(&mut table) };
    if count <= 0 || table.is_null() {
        return 1;
    }
    // getmntinfo owns the table. Read it before any further call to getmntinfo.
    for i in 0..count {
        let mut from = core::ptr::null();
        let mut to = from;
        let mut kind = from;
        unsafe {
            let flags = mount_fields(table, i, &mut from, &mut to, &mut kind);
            ps5_samples::line!(
                "{:?} on {:?} ({:?}, flags=0x{flags:x})",
                CStr::from_ptr(from),
                CStr::from_ptr(to),
                CStr::from_ptr(kind)
            );
        }
    }
    0
}
