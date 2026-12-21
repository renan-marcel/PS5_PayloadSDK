#![cfg_attr(panic = "abort", no_std)]
use ps5_samples::{entry, Args};
entry!(run);

use core::ffi::{c_char, c_void};
extern "C" {
    fn dlopen(path: *const c_char, mode: i32) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> i32;
    fn printf(fmt: *const c_char, ...) -> i32;
}
fn run(_: Args) -> i32 {
    unsafe {
        // RTLD_LAZY and RTLD_DEFAULT from the SDK's dlfcn.h.
        let lib = dlopen(c"libSceRandom.sprx".as_ptr(), 1);
        if lib.is_null() {
            return 1;
        }
        let symbol = dlsym(lib, c"sceRandomGetRandomNumber".as_ptr());
        let mut rc = 1;
        if !symbol.is_null() {
            // Use only the exact function signature exported by libSceRandom.
            let random: unsafe extern "C" fn(*mut u8, usize) -> i32 = core::mem::transmute(symbol);
            let mut buf = [0u8; 64];
            rc = random(buf.as_mut_ptr(), buf.len());
            if rc == 0 {
                ps5_samples::hexdump(&buf);
            }
        }
        if dlclose(lib) != 0 {
            return 1;
        }
        for (name, ptr) in [
            (c"main", main as *const ()),
            (c"printf", printf as *const ()),
        ] {
            let default = if cfg!(target_os = "linux") {
                core::ptr::null_mut()
            } else {
                (-2isize) as *mut c_void
            };
            let resolved = dlsym(default, name.as_ptr());
            ps5_samples::line!("{name:?}: {ptr:p} resolved={resolved:p}");
            if resolved.is_null() {
                rc = 1
            }
        }
        rc
    }
}
