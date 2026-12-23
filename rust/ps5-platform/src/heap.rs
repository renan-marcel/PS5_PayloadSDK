//! Explicit opt-in allocator for applications linked with libps5platform.
use core::alloc::{GlobalAlloc, Layout};
pub use ps5_sys::HeapStats;

/// Install once with #[global_allocator] in the application.
pub struct Ps5Heap;

/// Allocate a zero-filled buffer with the application's global allocator.
/// Install Ps5Heap in the application to use the SDK's direct memory.
#[cfg(any(feature = "alloc", test))]
pub fn try_buffer(len: usize) -> Result<alloc::vec::Vec<u8>, alloc::collections::TryReserveError> {
    let mut data = alloc::vec::Vec::new();
    try_resize_buffer(&mut data, len)?;
    Ok(data)
}

/// Keep the common prefix and zero newly exposed bytes. Reuse capacity on
/// shrink and regrowth. If reservation fails, leave length and contents intact.
#[cfg(any(feature = "alloc", test))]
pub fn try_resize_buffer(data: &mut alloc::vec::Vec<u8>, len: usize)
    -> Result<(), alloc::collections::TryReserveError>
{
    if len > data.capacity() {
        data.try_reserve_exact(len - data.len())?;
    }
    data.resize(len, 0);
    Ok(())
}

#[cfg(any(feature = "alloc", test))]
extern crate alloc;

#[test]
fn fallible_buffer() {
    assert_eq!(try_buffer(4).unwrap(), [0; 4]);
    assert!(try_buffer(usize::MAX).is_err());
    let mut data = try_buffer(1024).unwrap();
    data.fill(9);
    let storage = data.as_ptr();
    try_resize_buffer(&mut data, 2).unwrap();
    try_resize_buffer(&mut data, 1024).unwrap();
    assert_eq!(data.as_ptr(), storage);
    assert_eq!(&data[..2], &[9, 9]);
    assert!(data[2..].iter().all(|&v| v == 0));
    assert!(try_resize_buffer(&mut data, usize::MAX).is_err());
    assert_eq!(data.len(), 1024);
    assert_eq!(data[0], 9);
}

// The SDK provides locked arenas and accepts cross-thread frees. The default
// realloc allocates and copies, preserving the original alignment on growth.
unsafe impl GlobalAlloc for Ps5Heap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // Layout guarantees power-of-two alignment. The SDK requires at least 16.
        unsafe { ps5_sys::ps5_heap_memalign(layout.align().max(16), layout.size()) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, _: Layout) {
        // GlobalAlloc requires a live allocation from this allocator.
        unsafe { ps5_sys::ps5_heap_free(ptr) };
    }
}

/// Return an approximate snapshot, not a synchronization primitive.
pub fn stats() -> HeapStats {
    let mut snapshot = HeapStats::default();
    // The SDK only writes to this struct during the call.
    unsafe { ps5_sys::ps5_heap_stats(&mut snapshot) };
    snapshot
}

/// Ask the platform to return unused arena memory to its pool.
pub fn trim() {
    unsafe { ps5_sys::ps5_heap_trim() }
}
