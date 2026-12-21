#![cfg_attr(panic = "abort", no_std)]
use ps5_samples::{entry, Args};
entry!(run);

use core::ffi::{c_char, CStr};
extern "C" {
    fn sceNetInit() -> i32;
    fn sceNetPoolCreate(name: *const c_char, size: i32, flags: i32) -> i32;
    fn sceNetPoolDestroy(id: i32) -> i32;
    fn sceSslInit(size: usize) -> i32;
    fn sceSslTerm(id: i32) -> i32;
    fn sceHttp2Init(pool: i32, ssl: i32, size: usize, requests: i32) -> i32;
    fn sceHttp2Term(id: i32) -> i32;
    fn sceHttp2CreateTemplate(http: i32, agent: *const c_char, version: i32, proxy: i32) -> i32;
    fn sceHttp2DeleteTemplate(id: i32) -> i32;
    fn sceHttp2CreateRequestWithURL(
        template: i32,
        method: *const c_char,
        url: *const c_char,
        length: u64,
    ) -> i32;
    fn sceHttp2DeleteRequest(id: i32) -> i32;
    fn sceHttp2SendRequest(id: i32, data: *const u8, len: usize) -> i32;
    fn sceHttp2GetStatusCode(id: i32, status: *mut i32) -> i32;
    fn sceHttp2ReadData(id: i32, buf: *mut u8, size: usize) -> i32;
}
struct Resource(i32, unsafe extern "C" fn(i32) -> i32);
impl Drop for Resource {
    fn drop(&mut self) {
        unsafe {
            (self.1)(self.0);
        }
    }
}
fn own(id: i32, close: unsafe extern "C" fn(i32) -> i32) -> Result<Resource, i32> {
    if id < 0 {
        Err(id)
    } else {
        Ok(Resource(id, close))
    }
}
fn check(rc: i32) -> Result<(), i32> {
    if rc == 0 {
        Ok(())
    } else {
        Err(rc)
    }
}
fn get(url: &CStr) -> Result<(), i32> {
    // Each successful acquisition is dropped in reverse order, including on errors.
    unsafe {
        check(sceNetInit())?;
        let pool = own(
            sceNetPoolCreate(c"http2_get".as_ptr(), 32768, 0),
            sceNetPoolDestroy,
        )?;
        let ssl = own(sceSslInit(262144), sceSslTerm)?;
        let http = own(sceHttp2Init(pool.0, ssl.0, 262144, 1), sceHttp2Term)?;
        let template = own(
            sceHttp2CreateTemplate(http.0, c"http2_get/1.0".as_ptr(), 3, 1),
            sceHttp2DeleteTemplate,
        )?;
        let req = own(
            sceHttp2CreateRequestWithURL(template.0, c"GET".as_ptr(), url.as_ptr(), 0),
            sceHttp2DeleteRequest,
        )?;
        check(sceHttp2SendRequest(req.0, core::ptr::null(), 0))?;
        let mut status = 0;
        check(sceHttp2GetStatusCode(req.0, &mut status))?;
        if status != 200 {
            ps5_samples::line!("Status: {status}");
            return Err(status);
        }
        let mut buf = [0u8; 4096];
        loop {
            let n = sceHttp2ReadData(req.0, buf.as_mut_ptr(), buf.len());
            if n == 0 {
                return Ok(());
            }
            let bytes = buf.get(..n as usize).ok_or(n)?;
            ps5_samples::write(bytes).map_err(|_| -1)?;
        }
    }
}
fn run(args: Args) -> i32 {
    let url = args.nth(1).unwrap_or(c"https://example.org/");
    if !ps5_samples::web_url(url) {
        return 1;
    }
    if let Err(code) = get(url) {
        ps5_samples::line!("HTTP error: {code}");
        return 1;
    }
    0
}
