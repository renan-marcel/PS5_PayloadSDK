#![cfg_attr(panic = "abort", no_std)]
use ps5_samples::{entry, Args};
entry!(run);

use core::{
    ffi::{c_char, c_void},
    ptr::null_mut,
};
extern "C" {
    fn sceUserServiceInitialize(p: *mut c_void) -> i32;
    fn sceUserServiceTerminate() -> i32;
    fn sceSystemServiceLaunchWebBrowser(url: *const c_char, p: *mut c_void) -> i32;
}
fn run(args: Args) -> i32 {
    let url = args.nth(1).unwrap_or(c"https://example.org/");
    if !ps5_samples::web_url(url) {
        return 1;
    }
    unsafe {
        let initialized = sceUserServiceInitialize(null_mut()) == 0;
        let rc = sceSystemServiceLaunchWebBrowser(url.as_ptr(), null_mut());
        if initialized {
            sceUserServiceTerminate();
        }
        rc
    }
}
