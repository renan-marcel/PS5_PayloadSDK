#[no_mangle]
pub extern "C" fn rust_sum(a: u32, b: u32) -> u32 {
    a.wrapping_add(b)
}

extern "C" {
    fn c_fill(dst: *mut u8, capacity: usize, count: usize) -> i32;
}

#[no_mangle]
pub extern "C" fn rust_buffer_test() -> i32 {
    let mut buf = [0xa5u8; 6];
    let capacity = buf.len() - 2;
    let dst = buf[1..].as_mut_ptr();
    // C writes at most capacity bytes synchronously and retains no pointer.
    // The first and last bytes guard the four-byte destination.
    unsafe {
        if c_fill(dst, capacity, 0) != 0 || buf != [0xa5; 6] {
            return 1;
        }
        if c_fill(dst, capacity, capacity + 1) != -1 || buf != [0xa5; 6] {
            return 2;
        }
        if c_fill(dst, capacity, capacity) != 4 || buf != [0xa5, 0, 1, 2, 3, 0xa5] {
            return 3;
        }
    }
    0
}
