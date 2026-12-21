#![cfg_attr(panic = "abort", no_std)]
use ps5_samples::{entry, Args};
entry!(run);

use core::ffi::{c_char, CStr};
extern "C" {
    fn sceKernelGetHwModelName(buf: *mut c_char) -> i32;
    fn sceKernelGetHwSerialNumber(buf: *mut c_char) -> i32;
    fn sceKernelGetCpuFrequency() -> i64;
    fn sceKernelGetCpuTemperature(temp: *mut i32) -> i32;
    fn sceKernelGetSocSensorTemperature(index: i32, temp: *mut i32) -> i32;
}
fn run(args: Args) -> i32 {
    let mut error = false;
    let serial = args.skip(1).any(|s| s == c"--serial");
    for (label, read) in [
        (
            "Model",
            sceKernelGetHwModelName as unsafe extern "C" fn(*mut c_char) -> i32,
        ),
        ("S/N", sceKernelGetHwSerialNumber),
    ] {
        if label == "S/N" && !serial {
            continue;
        }
        let mut buf = [0u8; 1000];
        if unsafe { read(buf.as_mut_ptr().cast()) } == 0 {
            if let Ok(text) = CStr::from_bytes_until_nul(&buf) {
                ps5_samples::line!("{label}: {text:?}");
                continue;
            }
        }
        error = true;
    }
    let mut temp = 0;
    unsafe {
        if sceKernelGetSocSensorTemperature(0, &mut temp) == 0 {
            ps5_samples::line!("SoC temp: {temp} °C");
        } else {
            error = true
        }
        if sceKernelGetCpuTemperature(&mut temp) == 0 {
            ps5_samples::line!("CPU temp: {temp} °C");
        } else {
            error = true
        }
        ps5_samples::line!("CPU freq: {} MHz", sceKernelGetCpuFrequency() / 1_000_000);
    }
    error as i32
}
