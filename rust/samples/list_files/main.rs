#![cfg_attr(panic = "abort", no_std)]
use ps5_samples::{entry, Args};
entry!(run);

use core::ffi::{c_char, c_void, CStr};
extern "C" {
    fn ps5_opendir(path: *const c_char) -> *mut c_void;
    fn ps5_closedir(dir: *mut c_void) -> i32;
    fn next_name(dir: *mut c_void, name: *mut *const c_char) -> i32;
    fn path_kind(path: *const c_char) -> i32;
}
struct Directory(*mut c_void);
impl Drop for Directory {
    fn drop(&mut self) {
        unsafe {
            ps5_closedir(self.0);
        }
    }
}

fn visit(path: &mut [u8], len: usize, depth: usize) -> Result<(), ()> {
    if depth > 32 {
        return Err(());
    }
    let dir = unsafe { ps5_opendir(path.as_ptr().cast()) };
    if dir.is_null() {
        return Err(());
    }
    let dir = Directory(dir);
    loop {
        let mut p = core::ptr::null();
        match unsafe { next_name(dir.0, &mut p) } {
            0 => return Ok(()),
            1 => {}
            _ => return Err(()),
        }
        let name = unsafe { CStr::from_ptr(p) }.to_bytes();
        if name == b"." || name == b".." {
            continue;
        }
        let end = len + 1 + name.len();
        if end >= path.len() {
            return Err(());
        }
        path[len] = b'/';
        path[len + 1..end].copy_from_slice(name);
        path[end] = 0;
        match unsafe { path_kind(path.as_ptr().cast()) } {
            1 => visit(path, end, depth + 1)?,
            0 => {
                ps5_samples::write(&path[..end]).map_err(|_| ())?;
                ps5_samples::write(b"\n").map_err(|_| ())?;
            }
            _ => return Err(()),
        }
        path[len] = 0;
    }
}
fn run(_: Args) -> i32 {
    let mut path = [0u8; 1024];
    path[0] = b'.';
    visit(&mut path, 1, 0).is_err() as i32
}
