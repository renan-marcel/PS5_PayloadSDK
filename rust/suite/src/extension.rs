use crate::Check;
use ps5_platform::diagnostics::{flexible_memory, FlexibleMemory};

extern "C" {
    fn suite_payload() -> i32;
    fn suite_flex_probe(step: i32) -> i32;
}

pub const UNSUPPORTED: &str = "UNSUPPORTED DIRECT MEMORY";
pub fn profile() -> &'static str {
    if unsafe { suite_payload() } == 1 { "payload" }
    else if cfg!(target_os = "linux") { "host" }
    else { "native" }
}

fn optional(payload: bool, zero: bool, flex: bool) -> bool {
    payload && zero && flex
}
use core::{ffi::CStr, time::Duration};
use ps5_platform::{diagnostics::{memory_detailed, MemoryError, report, Error}, fs::{self, File}, sync::*, thread};

// Capture once per run, never cache the public API across calls.
pub struct Snapshots {
    pub unsupported: bool,
    flex: Option<FlexibleMemory>,
    memory: Option<ps5_sys::MemoryStats>,
    bytes: [u8; 321],
    len: usize,
}

impl Snapshots {
    pub fn new() -> Self {
        Self { unsupported: false, flex: None, memory: None, bytes: [0xaa; 321], len: 0 }
    }

    pub fn describe(&self, out: &mut impl core::fmt::Write) -> core::fmt::Result {
        write!(out, "{}", profile())?;
        if let Some(m) = self.memory { write!(out, " DIRECT {}B", m.total_bytes)?; }
        else if self.unsupported { write!(out, " DIRECT N/A")?; }
        else { write!(out, " DIRECT ?")?; }
        if let Some(m) = self.flex { write!(out, " FLEX {}/{}B", m.available, m.configured)?; }
        else { write!(out, " FLEX ?")?; }
        Ok(())
    }
}

pub fn check(step: usize, snapshots: &mut Snapshots) -> Check {
    let valid = match step {
        136 | 182 => {
            if step == 182 && (snapshots.unsupported || snapshots.memory.is_some()) {
                return Ok(());
            }
            snapshots.flex = flexible_memory().ok();
            let m = memory_detailed().map_err(|err| match err {
                MemoryError::ZeroTotal if optional(profile() == "payload", true, snapshots.flex.is_some()) => {
                    snapshots.unsupported = true;
                    UNSUPPORTED
                }
                MemoryError::ZeroTotal => "MEMORY FAIL ZERO TOTAL",
                MemoryError::Invalid => "MEMORY FAIL INVALID",
                MemoryError::Size(_) => "MEMORY FAIL SIZE",
                MemoryError::Ranges => "MEMORY FAIL QUERY",
            })?;
            snapshots.memory = Some(m);
            true
        }
        137..=140 => {
            let m = snapshots.memory.as_ref().ok_or("MEMORY FAIL SNAPSHOT")?;
            match step {
                137 => m.total_bytes > 0,
                138 => m.free_bytes <= m.total_bytes,
                139 => m.largest_bytes <= m.free_bytes,
                _ => (m.free_ranges == 0) == (m.free_bytes == 0),
            }
        }
        141 => core::mem::size_of::<ps5_sys::MemoryStats>() == 40,
        142 => matches!(report(&mut []), Err(Error::TooSmall(n)) if n > 1),
        143 => matches!(report(&mut [0; 2]), Err(Error::TooSmall(n)) if n > 2),
        144..=150 => {
            if step == 144 {
                snapshots.len = report(&mut snapshots.bytes[..320])
                    .map_err(|_| "REPORT FAIL PLATFORM")?.len();
            }
            let buf = &snapshots.bytes;
            let len = snapshots.len;
            let text = core::str::from_utf8(&buf[..len]).map_err(|_| "REPORT FAIL UTF8")?;
            match step {
                144 => text.starts_with("platform exec="),
                145 => text.contains(" shm="),
                146 => text.contains(" views="),
                147 => text.contains(" ranges="),
                148 => text.ends_with("MiB") && text.contains(" committed="),
                149 => buf[len] == 0,
                _ => buf[320] == 0xaa,
            }
        }
        151..=165 => return storage(step),
        166..=180 => return sync(step),
        181 => matches!(unsafe { suite_payload() }, 0 | 1),
        183..=185 => {
            let m = snapshots.flex.ok_or("FLEX FAIL QUERY")?;
            match step {
                183 => m.configured > 0,
                184 => m.available <= m.configured,
                _ => m.configured.checked_sub(m.available).is_some(),
            }
        }
        186..=192 => unsafe { suite_flex_probe(step as i32) == 1 },
        193 => optional(true, true, true) && !optional(false, true, true)
            && !optional(true, false, true) && !optional(true, true, false),
        194 => {
            let mut text = arrayvec::ArrayString::<128>::new();
            snapshots.describe(&mut text).is_ok() && text.starts_with(profile())
        }
        195 => {
            let mut text = arrayvec::ArrayString::<128>::new();
            snapshots.describe(&mut text).map_err(|_| "CAPABILITY FAIL FORMAT")?;
            text.contains(" DIRECT ") && text.contains(" FLEX ")
        }
        _ => false,
    };
    valid.then_some(()).ok_or("DIAGNOSTIC FAIL")
}

fn storage(step: usize) -> Check {
    let mut path = *b"/user/temp/sdk-XXXXXX\0";
    if unsafe { ps5_sys::mkdtemp(path.as_mut_ptr().cast()) }.is_null() {
        return Err("PERSIST FAIL ROOT");
    }
    let root = CStr::from_bytes_with_nul(&path).map_err(|_| "PERSIST FAIL PATH")?;
    let child = |name| {
        let mut buf = [0; 24];
        let n = root.to_bytes().len();
        buf[..n].copy_from_slice(root.to_bytes());
        buf[n..n+2].copy_from_slice(&[b'/', name]);
        buf
    };
    let (a, b) = (child(b'a'), child(b'b'));
    let a = CStr::from_bytes_until_nul(&a).map_err(|_| "PERSIST FAIL PATH")?;
    let b = CStr::from_bytes_until_nul(&b).map_err(|_| "PERSIST FAIL PATH")?;
    let result = file_case(step, root, a, b);
    // Only paths within the newly created private directory are eligible.
    for p in [a, b] {
        if fs::remove_file(p).is_err() { let _ = fs::remove_dir(p); }
    }
    fs::remove_dir(root).map_err(|_| "PERSIST FAIL CLEANUP")?;
    result
}

extern "C" {
    fn suite_path_error() -> i32;
}

// Mirror suite_path_error, never assume Linux and FreeBSD errno numbers match.
const MISSING: i32 = 1;
const EXISTS: i32 = 2;
const NOT_EMPTY: i32 = 3;

fn rejected<T>(result: Result<T, fs::PathError>, cause: i32) -> bool {
    result.is_err() && unsafe { suite_path_error() } == cause
}

fn contents(path: &CStr, expected: &[u8]) -> bool {
    let Ok(mut file) = File::open(path) else { return false; };
    let mut buf = [0; 4];
    file.read_exact(&mut buf[..expected.len()]).is_ok()
        && &buf[..expected.len()] == expected
        && file.seek_end() == Ok(expected.len() as u64)
        && file.close().is_ok()
}

fn file_case(step: usize, root: &CStr, a: &CStr, b: &CStr) -> Check {
    if step == 162 {
        return rejected(File::open(a), MISSING).then_some(()).ok_or("MISSING FAIL");
    }
    let valid = if matches!(step, 151 | 152 | 164 | 165) {
        fs::create_dir(a).map_err(|_| "DIR FAIL CREATE")?;
        match step {
            151 => true,
            152 => rejected(fs::create_dir(a), EXISTS),
            164 => fs::rename(a, b).is_ok() && fs::remove_dir(b).is_ok(),
            _ => fs::remove_dir(a).is_ok() && rejected(fs::remove_dir(a), MISSING),
        }
    } else {
        let mut file = File::create_new(a).map_err(|_| "PERSIST FAIL CREATE")?;
        file.write_all(b"A\0B").map_err(|_| "PERSIST FAIL WRITE")?;
        file.close().map_err(|_| "PERSIST FAIL CLOSE")?;
        let mut buf = [0; 3];
        match step {
            153 => true,
            154 => rejected(File::create_new(a), EXISTS) && contents(a, b"A\0B"),
            160 => fs::rename(a, b).is_ok() && rejected(File::open(a), MISSING) && contents(b, b"A\0B"),
            161 => fs::remove_file(a).is_ok() && rejected(File::open(a), MISSING),
            163 => rejected(fs::remove_dir(root), NOT_EMPTY),
            _ => {
                let mut f = File::open(a).map_err(|_| "PERSIST FAIL OPEN")?;
                match step {
                    155 => f.seek_end() == Ok(3),
                    156 => f.read_exact(&mut buf).is_ok() && buf == *b"A\0B",
                    157 => f.seek_to(2).is_ok() && f.read_exact(&mut buf[..1]).is_ok() && buf[0] == b'B',
                    158 => f.seek_end() == Ok(3) && f.write_all(b"C").is_ok() && f.close().is_ok() && contents(a, b"A\0BC"),
                    159 => f.set_len(1).is_ok() && f.close().is_ok() && contents(a, b"A"),
                    _ => false,
                }
            }
        }
    };
    valid.then_some(()).ok_or("PERSIST FAIL")
}

static SHARED: Mutex<u32> = Mutex::new(0);
fn worker() {
    if let Some(mut value) = SHARED.try_lock() { *value += 1; }
}

fn sync(step: usize) -> Check {
    let lock = Mutex::new(0);
    let rw = RwLock::new(1);
    let sem = Semaphore::new(1);
    let cv = Condvar::new();
    let ticket = cv.snapshot();
    let barrier = Barrier::new(2);
    let once = Once::new();
    let valid = match step {
        166..=168 => {
            let mut g = lock.try_lock().ok_or("LOCK FAIL")?;
            *g = 7;
            match step {
                166 => *g == 7,
                167 => lock.try_lock().is_none() && matches!(lock.lock_timeout(Duration::ZERO), Ok(None)),
                _ => { drop(g); lock.lock_timeout(Duration::ZERO).ok().flatten().as_deref() == Some(&7) }
            }
        }
        169..=170 => {
            let _reader = rw.try_read().ok_or("READ LOCK FAIL")?;
            if step == 169 { rw.try_read().as_deref() == Some(&1) } else { rw.try_write().is_none() }
        }
        171 => {
            let _writer = rw.try_write().ok_or("WRITE LOCK FAIL")?;
            rw.try_read().is_none() && rw.try_write().is_none()
        }
        172..=173 => {
            let permit = sem.try_acquire().ok_or("PERMIT FAIL")?;
            if step == 172 { sem.try_acquire().is_none() && matches!(sem.acquire_timeout(Duration::ZERO), Ok(None)) }
            else { drop(permit); matches!(sem.acquire_timeout(Duration::ZERO), Ok(Some(_))) }
        }
        174 => !cv.wait_changed(ticket, 8) && cv.wait_changed_timeout(ticket, Duration::ZERO) == Ok(false),
        175 => { cv.notify_all(); cv.wait_changed(ticket, 0) && cv.wait_changed_timeout(ticket, Duration::ZERO) == Ok(true) }
        176 => barrier.arrive() == Some(false) && !barrier.is_ready() && barrier.wait_ready_timeout(Duration::ZERO) == Ok(false),
        177 => barrier.arrive() == Some(false) && barrier.arrive() == Some(true)
            && barrier.is_ready() && barrier.wait_ready_timeout(Duration::ZERO) == Ok(true) && barrier.arrive().is_none(),
        178 => once.try_call_once(|| {}) && once.is_completed() && !once.try_call_once(|| {}),
        179 => {
            let mut entered = false;
            once.try_call_once(|| { entered = once.try_call_once(|| {}); }) && !entered
        }
        180 => {
            *SHARED.try_lock().ok_or("SYNC FAIL LOCK")? = 41;
            thread::spawn(&worker).map_err(|_| "SYNC FAIL CREATE")?
                .join().map_err(|_| "SYNC FAIL JOIN")?;
            SHARED.try_lock().as_deref() == Some(&42)
        }
        _ => false,
    };
    valid.then_some(()).ok_or("SYNC FAIL")
}
