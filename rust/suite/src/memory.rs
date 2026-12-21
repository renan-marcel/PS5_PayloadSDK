use super::{Check, HEAP};
use core::alloc::{GlobalAlloc, Layout};
use alloc::vec::Vec;
use core::{ffi::c_void, mem::MaybeUninit, ptr, slice};
use ps5_platform::heap;

struct Block {
    data: ptr::NonNull<u8>,
    layout: Layout,
}

impl Block {
    fn new(size: usize, align: usize) -> Result<Self, &'static str> {
        let layout = Layout::from_size_align(size, align).map_err(|_| "FAIL LAYOUT")?;
        if size == 0 { return Err("FAIL SIZE"); }
        let data = ptr::NonNull::new(unsafe { HEAP.alloc(layout) }).ok_or("FAIL ALLOC")?;
        let block = Self { data, layout };
        if !block.aligned() { return Err("FAIL ALIGN"); }
        unsafe { block.data.as_ptr().write_bytes(0xa5, size) };
        Ok(block)
    }

    fn aligned(&self) -> bool {
        self.data.as_ptr() as usize % self.layout.align() == 0
    }

    fn bytes(&mut self) -> &mut [u8] {
        // All bytes are initialized at creation or when extending the block.
        unsafe { slice::from_raw_parts_mut(self.data.as_ptr(), self.layout.size()) }
    }

    fn resize(&mut self, size: usize) -> Check {
        if size == 0 { return Err("FAIL SIZE"); }
        let layout = Layout::from_size_align(size, self.layout.align()).map_err(|_| "FAIL LAYOUT")?;
        let old = self.layout.size();
        // On failure the old allocation remains owned by self.
        let next = unsafe { HEAP.realloc(self.data.as_ptr(), self.layout, size) };
        self.data = ptr::NonNull::new(next).ok_or("REALLOC FAIL ALLOC")?;
        self.layout = layout;
        if size > old {
            unsafe { next.add(old).write_bytes(0, size - old) };
        }
        self.aligned().then_some(()).ok_or("REALLOC FAIL ALIGN")
    }
}

impl Drop for Block {
    fn drop(&mut self) {
        unsafe { HEAP.dealloc(self.data.as_ptr(), self.layout) };
    }
}

pub fn alignment() -> Check {
    for align in [8, 16, 64, 256, 4096, 16384] {
        let mut block = Block::new(513, align)?;
        if block.bytes().iter().any(|&v| v != 0xa5) { return Err("ALIGN FAIL DATA"); }
    }
    Ok(())
}

pub fn resize() -> Check {
    let mut block = Block::new(257, 256)?;
    for (i, byte) in block.bytes().iter_mut().enumerate() {
        *byte = i as u8;
    }
    for size in [8192, 97] {
        block.resize(size)?;
        if block.bytes()[..size.min(257)].iter().enumerate().any(|(i, &v)| v != i as u8) {
            return Err("REALLOC FAIL DATA");
        }
    }
    Ok(())
}

pub fn fragmentation() -> Check {
    let mut slots = Vec::new();
    slots.try_reserve_exact(32).map_err(|_| "FRAGMENT FAIL SLOTS")?;
    for i in 0..32 {
        let mut block = Block::new(128 + i * 32, 16)?;
        block.bytes().fill(i as u8);
        slots.push(Some(block));
    }
    for slot in slots.iter_mut().step_by(2) { *slot = None; }
    for slot in slots.iter_mut().step_by(2) { *slot = Some(Block::new(96, 16)?); }
    for (i, slot) in slots.iter_mut().enumerate() {
        let expected = if i % 2 == 0 { 0xa5 } else { i as u8 };
        let block = slot.as_mut().ok_or("FRAGMENT FAIL SLOT")?;
        if block.bytes().iter().any(|&v| v != expected) { return Err("FRAGMENT FAIL DATA"); }
    }
    Ok(())
}

const TRANSFER: Layout = Layout::new::<[u8; 4096]>();

extern "C" fn release(arg: *mut c_void) -> *mut c_void {
    // pthread_create transfers the initialized allocation to this worker alone.
    let data = arg.cast::<u8>();
    let valid = unsafe { slice::from_raw_parts(data, TRANSFER.size()) }.iter().all(|&v| v == 0x5a);
    unsafe { HEAP.dealloc(data, TRANSFER) };
    if valid { ptr::null_mut() } else { ptr::dangling_mut::<u8>().cast() }
}

pub fn handoff() -> Check {
    let data = ptr::NonNull::new(unsafe { HEAP.alloc(TRANSFER) }).ok_or("CROSS FAIL ALLOC")?;
    unsafe { data.as_ptr().write_bytes(0x5a, TRANSFER.size()) };
    let mut handle = MaybeUninit::uninit();
    let rc = unsafe {
        ps5_sys::pthread_create(handle.as_mut_ptr(), ptr::null(), release, data.as_ptr().cast())
    };
    if rc != 0 {
        unsafe { HEAP.dealloc(data.as_ptr(), TRANSFER) };
        return Err("CROSS FAIL CREATE");
    }
    let mut result = ptr::null_mut();
    if unsafe { ps5_sys::pthread_join(handle.assume_init(), &mut result) } != 0 {
        return Err("CROSS FAIL JOIN");
    }
    result.is_null().then_some(()).ok_or("CROSS FAIL DATA")
}

pub fn statistics() -> Check {
    const SIZE: usize = 65536;
    let before = heap::stats().in_use_bytes;
    let block = Block::new(SIZE, 64)?;
    let during = heap::stats();
    drop(block);
    heap::trim();
    let after = heap::stats();
    if during.in_use_bytes.saturating_sub(before) < SIZE || during.mapped_bytes < during.in_use_bytes {
        return Err("STATS FAIL GROW");
    }
    if during.in_use_bytes.saturating_sub(after.in_use_bytes) < SIZE {
        return Err("STATS FAIL FREE");
    }
    Ok(())
}
