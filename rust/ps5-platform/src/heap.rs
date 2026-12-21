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
    data.try_reserve_exact(len)?;
    data.resize(len, 0);
    Ok(data)
}

#[cfg(any(feature = "alloc", test))]
extern crate alloc;

#[test]
fn fallible_buffer() {
    assert_eq!(try_buffer(4).unwrap(), [0; 4]);
    assert!(try_buffer(usize::MAX).is_err());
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
