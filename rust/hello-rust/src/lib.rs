#![cfg_attr(not(test), no_std)]

use core::ffi::{c_char, c_int};

// The SDK's CRT calls main with argc, argv and envp. No argument is dereferenced.
#[cfg_attr(not(test), no_mangle)]
pub extern "C" fn main(
    _argc: c_int,
    _argv: *mut *mut c_char,
    _envp: *mut *mut c_char,
) -> c_int {
    match ps5_platform::notify("Rust - APP OK") {
        Ok(()) => 0,
        Err(_) => 1,
    }
}

#[cfg(not(test))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    extern "C" {
        fn abort() -> !;
    }
    // Never unwind into the CRT.
    unsafe { abort() }
}

#[cfg(test)]
mod tests {
    use core::ptr::null_mut;
    use core::sync::atomic::{AtomicI32, Ordering::Relaxed};
    use ps5_sys::NotifyRequest;

    static RESPONSE: AtomicI32 = AtomicI32::new(0);

    #[no_mangle]
    unsafe extern "C" fn sceKernelSendNotificationRequest(
        first: i32,
        req: *mut NotifyRequest,
        size: usize,
        last: i32,
    ) -> i32 {
        if first != 0 || last != 0 || size != core::mem::size_of::<NotifyRequest>()
            || req.is_null() || !(*req).message.starts_with(b"Rust - APP OK\0")
        {
            return -1;
        }
        RESPONSE.load(Relaxed)
    }

    #[test]
    fn entry_reports_notification_result() {
        assert_eq!(super::main(0, null_mut(), null_mut()), 0);
        RESPONSE.store(-42, Relaxed);
        assert_eq!(super::main(0, null_mut(), null_mut()), 1);
    }
}
