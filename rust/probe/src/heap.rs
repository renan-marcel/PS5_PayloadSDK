extern crate alloc;

use self::alloc::{string::String, vec::Vec};
use core::alloc::{GlobalAlloc, Layout};
use core::sync::atomic::{AtomicUsize, Ordering::Relaxed};

#[cfg(target_os = "linux")]
extern "C" {
    #[link_name = "memalign"]
    fn ps5_heap_memalign(align: usize, size: usize) -> *mut u8;
    #[link_name = "free"]
    fn ps5_heap_free(ptr: *mut u8);
}

#[cfg(target_os = "freebsd")]
use ps5_sys::{ps5_heap_free, ps5_heap_memalign};

#[cfg(feature = "platform")]
#[no_mangle]
pub extern "C" fn rust_notify_test() -> i32 {
    match ps5_platform::notify("Rust - PS5-PLATFORM OK") {
        Ok(()) => 0,
        Err(ps5_platform::NotifyError::System(code)) => code,
        Err(_) => -1,
    }
}

#[cfg(all(feature = "sys", not(feature = "platform")))]
#[no_mangle]
pub extern "C" fn rust_notify_test() -> i32 {
    let mut req = ps5_sys::NotifyRequest {
        reserved: [0; 45],
        message: [0; 3075],
    };
    let text = b"Rust - PS5-SYS OK";
    req.message[..text.len()].copy_from_slice(text);
    let size = core::mem::size_of_val(&req);
    // The stack request stays valid throughout this synchronous SDK call.
    unsafe { ps5_sys::sceKernelSendNotificationRequest(0, &mut req, size, 0) }
}

struct Heap;
#[global_allocator]
static HEAP: Heap = Heap;
static LIVE: AtomicUsize = AtomicUsize::new(0);

// Both backends accept power-of-two alignments and free their own blocks.
// GlobalAlloc's default realloc preserves alignment by allocating and copying.
unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = ps5_heap_memalign(layout.align().max(16), layout.size());
        if !ptr.is_null() {
            LIVE.fetch_add(1, Relaxed);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, _: Layout) {
        ps5_heap_free(ptr);
        LIVE.fetch_sub(1, Relaxed);
    }
}

#[path = "allocation.rs"]
mod allocation;
