//! Safe interfaces for no_std applications linked with PS5_PayloadSDK.
#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

pub mod heap;
pub mod fs;
pub mod diagnostics;
pub mod sync;
pub mod time;
pub mod thread;
pub mod channel;

use ps5_sys::NotifyRequest;

/// Version of the linked platform crate.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotifyError {
    TooLong,
    InteriorNul,
    System(i32),
}

/// Submit a UTF-8 message of at most 3074 bytes without truncation.
/// Success means the system accepted the request. Display is asynchronous.
pub fn notify(message: &str) -> Result<(), NotifyError> {
    let mut req = NotifyRequest {
        reserved: [0; 45],
        message: [0; 3075],
    };
    if message.len() >= req.message.len() {
        return Err(NotifyError::TooLong);
    }
    if message.as_bytes().contains(&0) {
        return Err(NotifyError::InteriorNul);
    }
    req.message[..message.len()].copy_from_slice(message.as_bytes());
    let size = core::mem::size_of_val(&req);
    // The SDK consumes the writable, NUL-terminated request during this call.
    let rc = unsafe { ps5_sys::sceKernelSendNotificationRequest(0, &mut req, size, 0) };
    match rc {
        0 => Ok(()),
        code => Err(NotifyError::System(code)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[no_mangle]
    unsafe extern "C" fn sceKernelSendNotificationRequest(
        _: i32, req: *mut NotifyRequest, _: usize, _: i32,
    ) -> i32 {
        // notify passes a fully initialized request for this synchronous call.
        let bytes = unsafe { &(*req).message };
        if bytes[3074] != 0 { return -1; }
        if bytes.starts_with(b"fail") { return -42; }
        0
    }

    #[test]
    fn reserves_terminator_and_counts_utf8_bytes() {
        let bytes = [b'x'; 3074];
        assert_eq!(notify(core::str::from_utf8(&bytes).unwrap()), Ok(()));
        assert_eq!(notify(&"é".repeat(1538)), Err(NotifyError::TooLong));
    }

    #[test]
    fn rejects_embedded_nul() {
        assert_eq!(notify("a\0b"), Err(NotifyError::InteriorNul));
    }

    #[test]
    fn preserves_system_error() {
        assert_eq!(notify("fail"), Err(NotifyError::System(-42)));
    }
}
