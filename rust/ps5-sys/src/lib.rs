//! Raw declarations for PS5_PayloadSDK. Link the platform archive in the final C build.
#![no_std]

use core::ffi::{c_int, c_void};

#[repr(C)]
#[derive(Default)]
pub struct Timespec {
    pub tv_sec: i64,
    pub tv_nsec: i64,
}

#[cfg(target_os = "linux")]
pub const CLOCK_MONOTONIC: c_int = 1;
#[cfg(target_os = "freebsd")]
pub const CLOCK_MONOTONIC: c_int = 4;

// SDK sys/_pthreadtypes.h uses an opaque pointer. The glibc test host uses unsigned long.
#[cfg(target_os = "linux")]
pub type Pthread = core::ffi::c_ulong;
#[cfg(not(target_os = "linux"))]
pub type Pthread = *mut c_void;

/// Layout used by samples/hello_world/main.c. Zero reserved bytes and terminate the message.
#[repr(C)]
pub struct NotifyRequest {
    pub reserved: [u8; 45],
    pub message: [u8; 3075],
}

const _: () = {
    assert!(core::mem::size_of::<NotifyRequest>() == 3120);
    assert!(core::mem::align_of::<NotifyRequest>() == 1);
    assert!(core::mem::offset_of!(NotifyRequest, message) == 45);
};

#[repr(C)]
#[derive(Default, Debug, Copy, Clone)]
pub struct MemoryStats {
    pub total_bytes: u64,
    pub free_bytes: u64,
    pub largest_bytes: u64,
    pub flexible_bytes: u64,
    pub free_ranges: u32,
}

const _: () = assert!(core::mem::size_of::<MemoryStats>() == 40);
const _: () = assert!(core::mem::offset_of!(MemoryStats, free_ranges) == 32);

/// Values of `MemoryInfo::direct_status`.
pub const PS5_MEMORY_OK: i32 = 0;
pub const PS5_MEMORY_SIZE_ERROR: i32 = 1;
pub const PS5_MEMORY_RANGE_ERROR: i32 = 2;
pub const PS5_MEMORY_INCOMPLETE: i32 = 3;
pub const PS5_MEMORY_INVALID: i32 = 4;

/// Mirrors `struct ps5_memory_info`. Read a value only when its status or result says it was read.
#[repr(C)]
#[derive(Default, Debug, Copy, Clone)]
pub struct MemoryInfo {
    pub direct_total: i64,
    pub direct_free: u64,
    pub direct_largest: u64,
    pub flexible_configured: u64,
    pub flexible_available: u64,
    pub direct_ranges: u32,
    pub direct_status: i32,
    pub direct_result: i32,
    pub flexible_configured_result: i32,
    pub flexible_available_result: i32,
}

const _: () = assert!(core::mem::size_of::<MemoryInfo>() == 64);
const _: () = assert!(core::mem::offset_of!(MemoryInfo, direct_ranges) == 40);
const _: () = assert!(core::mem::offset_of!(MemoryInfo, flexible_available_result) == 56);

#[cfg(target_os = "freebsd")]
pub type Mode = u16;
#[cfg(target_os = "linux")]
pub type Mode = u32;

extern "C" {
    pub fn sceKernelConfiguredFlexibleMemorySize(configured: *mut usize) -> i32;
    pub fn sceKernelAvailableFlexibleMemorySize(available: *mut usize) -> i32;
    pub fn ps5_memory_query_ex(out: *mut MemoryStats, raw_total: *mut i64) -> bool;
    pub fn ps5_memory_query(out: *mut MemoryStats) -> bool;
    pub fn ps5_memory_info_query(out: *mut MemoryInfo) -> bool;
    pub fn ps5_platform_report(line: *mut core::ffi::c_char, size: usize) -> c_int;
    pub fn open(path: *const core::ffi::c_char, flags: c_int, ...) -> c_int;
    pub fn mkdir(path: *const core::ffi::c_char, mode: Mode) -> c_int;
    pub fn mkdtemp(template: *mut core::ffi::c_char) -> *mut core::ffi::c_char;
    pub fn rmdir(path: *const core::ffi::c_char) -> c_int;
    pub fn rename(old: *const core::ffi::c_char, new: *const core::ffi::c_char) -> c_int;
    pub fn clock_gettime(clock: c_int, out: *mut Timespec) -> c_int;
    pub fn clock_getres(clock: c_int, out: *mut Timespec) -> c_int;
    pub fn nanosleep(request: *const Timespec, remaining: *mut Timespec) -> c_int;
    pub fn pthread_create(
        thread: *mut Pthread,
        attrs: *const c_void,
        start: extern "C" fn(*mut c_void) -> *mut c_void,
        arg: *mut c_void,
    ) -> c_int;
    pub fn pthread_join(thread: Pthread, result: *mut *mut c_void) -> c_int;
    pub fn usleep(microseconds: u32) -> c_int;
    pub fn mkstemp(template: *mut core::ffi::c_char) -> c_int;
    pub fn unlink(path: *const core::ffi::c_char) -> c_int;
    pub fn close(fd: c_int) -> c_int;
    pub fn write(fd: c_int, buf: *const u8, len: usize) -> isize;
    pub fn read(fd: c_int, buf: *mut u8, len: usize) -> isize;
    pub fn lseek(fd: c_int, offset: i64, whence: c_int) -> i64;
    pub fn ftruncate(fd: c_int, length: i64) -> c_int;
    pub fn ps5_heap_stats(out: *mut HeapStats);
    pub fn ps5_heap_trim();
    /// Use a power-of-two alignment. A null result indicates allocation failure.
    pub fn ps5_heap_memalign(alignment: usize, bytes: usize) -> *mut u8;
    /// Pass only a live block from the platform heap or null.
    pub fn ps5_heap_free(pointer: *mut u8);
    /// Pass a writable request with its exact byte size and zero for both flags.
    pub fn sceKernelSendNotificationRequest(
        first: c_int,
        request: *mut NotifyRequest,
        size: usize,
        last: c_int,
    ) -> c_int;
}

/// Snapshot from ps5platform/heap.h on the 64-bit SDK ABI.
#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct HeapStats {
    pub range_base: usize,
    pub range_bytes: usize,
    pub mapped_bytes: usize,
    pub peak_bytes: usize,
    pub segments: u32,
    pub libc_fallbacks: u64,
    pub arenas: u32,
    pub in_use_bytes: usize,
}

const _: () = {
    assert!(core::mem::size_of::<HeapStats>() == 64);
    assert!(core::mem::offset_of!(HeapStats, libc_fallbacks) == 40);
    assert!(core::mem::offset_of!(HeapStats, in_use_bytes) == 56);
};
