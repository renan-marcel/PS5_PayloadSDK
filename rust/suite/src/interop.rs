use super::Check;
use core::{ffi::{c_char, c_int, c_void}, hint::black_box as input, mem, time::Duration};
use ps5_platform::{fs::TempFile, time};

#[derive(Clone, Copy, PartialEq)]
#[repr(C)]
struct Record {
    tag: u8,
    value: u32,
    delta: i16,
}

// Wire format has no ABI padding. All multibyte fields are little-endian.
const SAMPLE: Record = Record { tag: 1, value: 0x12345678, delta: -2 };
const WIRE: [u8; 7] = [1, 0x78, 0x56, 0x34, 0x12, 0xfe, 0xff];

fn pack(r: Record) -> [u8; 7] {
    let mut bytes = [0; 7];
    bytes[0] = r.tag;
    bytes[1..5].copy_from_slice(&r.value.to_le_bytes());
    bytes[5..].copy_from_slice(&r.delta.to_le_bytes());
    bytes
}

fn unpack(bytes: &[u8]) -> Option<Record> {
    if bytes.len() != 7 { return None; }
    Some(Record {
        tag: bytes[0],
        value: u32::from_le_bytes(bytes[1..5].try_into().ok()?),
        delta: i16::from_le_bytes(bytes[5..].try_into().ok()?),
    })
}

fn binary_file() -> Check {
    let mut file = TempFile::new().map_err(|_| "BINARY FAIL CREATE")?;
    file.write_all(&pack(SAMPLE)).map_err(|_| "BINARY FAIL WRITE")?;
    file.rewind().map_err(|_| "BINARY FAIL SEEK")?;
    let mut bytes = [0; 7];
    let mut n = 0;
    while n < bytes.len() {
        let count = file.read(&mut bytes[n..]).map_err(|_| "BINARY FAIL READ")?;
        if count == 0 { return Err("BINARY FAIL SHORT"); }
        n += count;
    }
    file.close().map_err(|_| "BINARY FAIL CLOSE")?;
    (unpack(&bytes) == Some(SAMPLE)).then_some(()).ok_or("BINARY FAIL DATA")
}

extern "C" {
    fn suite_layout(size: usize, alignment: usize, value: usize, delta: usize) -> c_int;
    fn suite_adjust(record: Record) -> Record;
    fn suite_callback(f: extern "C" fn(i32, i32) -> i32, seed: i32) -> i32;
    fn suite_strlen(s: *const c_char) -> usize;
    fn suite_sort(p: *mut i32, count: usize, cmp: extern "C" fn(*const c_void, *const c_void) -> c_int);
}

extern "C" fn combine(a: i32, b: i32) -> i32 { a.wrapping_mul(10).wrapping_add(b) }

extern "C" fn compare(a: *const c_void, b: *const c_void) -> c_int {
    // qsort passes pointers to initialized elements of our i32 slice.
    unsafe { (*a.cast::<i32>()).cmp(&*b.cast::<i32>()) as c_int }
}

pub fn check(step: usize) -> Check {
    let (ok, error) = match step {
        42 => {
            let n = input(0x12345678u32);
            (n.to_be_bytes() == [0x12, 0x34, 0x56, 0x78] &&
                n.to_le_bytes() == [0x78, 0x56, 0x34, 0x12], "ENDIAN FAIL")
        }
        43 => (pack(input(SAMPLE)) == WIRE, "PACK FAIL"),
        44 => (unpack(input(&WIRE)) == Some(SAMPLE), "UNPACK FAIL"),
        45 => ((0..7).all(|n| unpack(input(&WIRE[..n])).is_none())
            && unpack(input(&[0; 8])).is_none(), "BOUNDS FAIL"),
        46 => return binary_file(),
        47 => (time::realtime().is_ok_and(|d| d.as_secs() > 0), "REALTIME FAIL"),
        48 => (time::resolution().is_ok_and(|d| !d.is_zero()), "RESOLUTION FAIL"),
        49 => {
            let leap = |y: u32| y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
            (input([1900, 2000, 2024, 2100]).map(leap) == [false, true, true, false], "LEAP YEAR FAIL")
        }
        50 => {
            let start = input(Duration::from_millis(999));
            let end = start + Duration::from_micros(1500);
            (end == Duration::new(1, 500_000) && start.checked_sub(end).is_none(), "DURATION FAIL")
        }
        51 => {
            let now = || time::monotonic().map_err(|_| "DEADLINE FAIL CLOCK");
            let deadline = now()? + Duration::from_millis(20);
            for _ in 0..10 {
                let remaining = deadline.saturating_sub(now()?);
                if remaining.is_zero() { return Ok(()); }
                time::sleep(remaining).map_err(|_| "DEADLINE FAIL SLEEP")?;
            }
            (now()? >= deadline, "DEADLINE FAIL")
        }
        52 => (unsafe { suite_layout(mem::size_of::<Record>(), mem::align_of::<Record>(),
            mem::offset_of!(Record, value), mem::offset_of!(Record, delta)) } == 1, "ABI LAYOUT FAIL"),
        53 => (unsafe { suite_adjust(SAMPLE) } == Record { tag: 254, value: 0x12345676, delta: -2 }, "STRUCT FAIL"),
        54 => (unsafe { suite_callback(combine, 1) } == 123, "CALLBACK FAIL"),
        55 => (unsafe { suite_strlen(c"Olá".as_ptr()) } == 4, "C STRING FAIL"),
        56 => {
            let mut v = [7, i32::MIN, 0, 7, i32::MAX, -3];
            unsafe { suite_sort(v.as_mut_ptr(), v.len(), compare) };
            (v == [i32::MIN, -3, 0, 7, 7, i32::MAX], "QSORT FAIL")
        }
        _ => return Err("UNKNOWN STEP"),
    };
    ok.then_some(()).ok_or(error)
}
