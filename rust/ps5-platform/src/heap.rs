//! Explicit opt-in allocator for applications linked with libps5platform.
use core::alloc::{GlobalAlloc, Layout};
pub use ps5_sys::HeapStats;

/// Install once with #[global_allocator] in the application.
pub struct Ps5Heap;

// The SDK provides locked arenas and accepts cross-thread frees. The default
// realloc allocates and copies, preserving the original alignment on growth.
unsafe impl GlobalAlloc for Ps5Heap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ps5_sys::ps5_heap_memalign(layout.align().max(16), layout.size())
    }

    unsafe fn dealloc(&self, ptr: *mut u8, _: Layout) {
        ps5_sys::ps5_heap_free(ptr);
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
