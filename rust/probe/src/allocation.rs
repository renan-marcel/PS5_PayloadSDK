use super::{LIVE, Relaxed, String, Vec};
#[repr(align(64))]
struct Entry(u32);

fn exercise() -> i32 {
    let mut v = Vec::new();
    if v.try_reserve_exact(1).is_err() {
        return 1;
    }
    v.push(Entry(42));
    if v.try_reserve_exact(63).is_err() || v.first().map(|x| x.0) != Some(42) {
        return 2;
    }
    if v.as_ptr() as usize % 64 != 0 {
        return 3;
    }
    let mut s = String::new();
    if s.try_reserve_exact(16).is_err() {
        return 4;
    }
    s.push_str("PS5 ");
    s.push_str("Rust");
    if s != "PS5 Rust" || LIVE.load(Relaxed) != 2 {
        return 4;
    }
    0
}

#[no_mangle]
pub extern "C" fn rust_heap_test() -> i32 {
    let status = exercise();
    if LIVE.load(Relaxed) != 0 { 5 } else { status }
}
