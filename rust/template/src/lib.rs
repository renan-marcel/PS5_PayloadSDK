#![cfg_attr(not(test), no_std)]
mod app;

#[cfg(all(feature = "alloc", not(test)))]
#[global_allocator]
static HEAP: ps5_platform::heap::Ps5Heap = ps5_platform::heap::Ps5Heap;

#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn main(
    _: i32, _: *mut *mut core::ffi::c_char, _: *mut *mut core::ffi::c_char,
) -> i32 {
    #[cfg(feature = "alloc")]
    let Ok(mut buf) = ps5_platform::heap::try_buffer(96) else { return 2 };
    #[cfg(not(feature = "alloc"))]
    let mut buf = [0; 96];
    let result = app::run("Rust App", &[10, 20, 30], &mut buf, |s| ps5_platform::notify(s).is_ok());
    i32::from(result.is_err())
}

#[cfg(not(test))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    extern "C" { fn abort() -> !; }
    unsafe { abort() }
}

#[test]
fn example() {
    assert_eq!(app::run("Rust App", &[10, 20, 30], &mut [0; 96],
        |s| s == "Rust App | N 3 | SUM 60"), Ok(()));
}
