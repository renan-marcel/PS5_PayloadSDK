#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

extern crate alloc;
use alloc::{string::String, vec::Vec};
use core::alloc::{GlobalAlloc, Layout};
use core::ffi::{c_char, c_int};
use core::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use ps5_platform::{fs::Error, heap::Ps5Heap, notify};

#[path = "../../probe/src/basic.rs"]
mod basic;
#[path = "../../probe/src/allocation.rs"]
mod allocation;
#[path = "../../starter/src/check.rs"]
mod starter;
#[path = "../../filesystem/src/check.rs"]
mod filesystem;
#[path = "../../threads/src/check.rs"]
mod threads;
#[path = "../../timer/src/check.rs"]
mod timer;
mod channel;
mod directory;
mod file_ops;
mod memory;
mod batch;
mod interop;
mod stress;
mod ecosystem;
mod diagnostics;
mod storage;
mod concurrency;
mod project;
mod reference;
mod extension;
mod telemetry;
mod paths;
use telemetry::{Archive, Entry, Mode, Run};

const VERSION: &str = env!("CARGO_PKG_VERSION");

extern "C" {
    fn suite_join_failed() -> bool;
    fn suite_mode() -> c_int;
    fn suite_persist() -> c_int;
    #[cfg(target_os = "linux")]
    fn suite_begin_step(id: c_int);
    fn suite_quick() -> c_int;
    fn c_check_entry(entry: extern "C" fn(c_int, *mut *mut c_char, *mut *mut c_char) -> c_int) -> i32;
    fn c_check_sum() -> i32;
    fn c_check_buffer() -> i32;
    fn abort() -> !;
}

static LIVE: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
struct CountedHeap;
#[global_allocator]
static HEAP: CountedHeap = CountedHeap;

// Delegate both operations to the same platform allocator, counting live blocks.
unsafe impl GlobalAlloc for CountedHeap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // Forward the caller's unmodified GlobalAlloc layout.
        let ptr = unsafe { Ps5Heap.alloc(layout) };
        if !ptr.is_null() {
            LIVE.fetch_add(1, Relaxed);
            let total = BYTES.fetch_add(layout.size(), Relaxed) + layout.size();
            PEAK.fetch_max(total, Relaxed);
        }
        ptr
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        BYTES.fetch_sub(layout.size(), Relaxed);
        // This pointer and layout came from the same underlying allocator.
        unsafe { Ps5Heap.dealloc(ptr, layout) };
        LIVE.fetch_sub(1, Relaxed);
    }
}

type Check = Result<(), &'static str>;

fn check(step: usize, snapshots: &mut extension::Snapshots) -> Check {
    match step {
        1 => (unsafe { c_check_sum() } == 1).then_some(()).ok_or("SUM FAIL"),
        2 => match unsafe { c_check_buffer() } {
            0 => Ok(()),
            1 => Err("BUFFER FAIL ZERO"),
            2 => Err("BUFFER FAIL LIMIT"),
            _ => Err("BUFFER FAIL DATA"),
        },
        3 => match allocation::rust_heap_test() {
            0 => Ok(()),
            1 => Err("HEAP FAIL VEC"),
            2 => Err("HEAP FAIL GROW"),
            3 => Err("HEAP FAIL ALIGN"),
            4 => Err("HEAP FAIL STRING"),
            _ => Err("HEAP FAIL FREE"),
        },
        // Step 4 sends the status directly with the raw SDK declaration.
        4 => Ok(()),
        5 => (notify("a\0b") == Err(ps5_platform::NotifyError::InteriorNul))
            .then_some(()).ok_or("PS5-PLATFORM FAIL NUL"),
        6 => (unsafe { c_check_entry(main) } == 1).then_some(()).ok_or("APP FAIL ENTRY"),
        7 => {
            let text = starter::message()?;
            if text != "Rust - APP HEAP OK" || ps5_platform::heap::stats().mapped_bytes == 0 {
                return Err("APP HEAP FAIL STATS");
            }
            drop(text);
            ps5_platform::heap::trim();
            Ok(())
        }
        8 => match filesystem::check() {
            Ok(true) => Ok(()),
            Ok(false) => Err("FS FAIL DATA"),
            Err(Error::Create) => Err("FS FAIL CREATE"),
            Err(Error::Unlink) => Err("FS FAIL UNLINK"),
            Err(Error::Write) => Err("FS FAIL WRITE"),
            Err(Error::Seek) => Err("FS FAIL SEEK"),
            Err(Error::Read | Error::UnexpectedEof) => Err("FS FAIL READ"),
            Err(Error::Close) => Err("FS FAIL CLOSE"),
        },
        9 => threads::check(),
        10 => timer::check(),
        11 => channel::check(),
        22 => memory::alignment(),
        23 => memory::resize(),
        24 => memory::fragmentation(),
        25 => memory::handoff(),
        26 => memory::statistics(),
        27..=41 => batch::check(step),
        42..=56 => interop::check(step),
        57..=60 => stress::check(step),
        61..=75 => diagnostics::check(step),
        76..=77 | 84..=90 => storage::check(step),
        91..=105 => concurrency::check(step),
        106..=120 => project::check(step),
        121..=135 => reference::check(step),
        136..=195 => extension::check(step, snapshots),
        _ => Err("UNKNOWN STEP"),
    }?;
    (LIVE.load(Relaxed) == 0 && BYTES.load(Relaxed) == 0).then_some(()).ok_or("HEAP FAIL FREE")
}

fn raw_notify(text: &str) -> bool {
    let mut req = ps5_sys::NotifyRequest { reserved: [0; 45], message: [0; 3075] };
    req.message[..text.len()].copy_from_slice(text.as_bytes());
    let size = core::mem::size_of_val(&req);
    unsafe { ps5_sys::sceKernelSendNotificationRequest(0, &mut req, size, 0) == 0 }
}

const LABELS: &[&str] = &[
    "SUM OK", "BUFFER OK", "HEAP OK", "PS5-SYS OK", "PS5-PLATFORM OK",
    "APP OK", "APP HEAP OK", "FILESYSTEM OK", "THREADS OK", "TIMER OK", "CHANNEL OK",
    "DIRECTORY OK", "FILES OK", "LIST OK", "RENAME OK", "CLEANUP OK",
    "SEEK OK", "OVERWRITE OK", "APPEND OK", "TRUNCATE OK", "EOF OK",
    "ALIGN OK", "REALLOC OK", "FRAGMENT OK", "CROSS FREE OK", "HEAP STATS OK",
    "UTF8 OK", "INVALID UTF8 OK", "UTF16 OK", "PARSE OK", "FORMAT OK",
    "MUTEX OK", "TRYLOCK OK", "SEM COUNT OK", "SEM POST OK", "SEM THREAD OK",
    "F32 OK", "F64 OK", "IEEE OK", "CONVERT OK", "DOT PRODUCT OK",
    "ENDIAN OK", "PACK OK", "UNPACK OK", "BOUNDS OK", "BINARY FILE OK",
    "REALTIME OK", "RESOLUTION OK", "LEAP YEAR OK", "DURATION OK", "DEADLINE OK",
    "ABI LAYOUT OK", "STRUCT OK", "CALLBACK OK", "C STRING OK", "QSORT OK",
    "HEAP STRESS OK", "THREAD STRESS OK", "FILE STRESS OK", "INTEGRATION OK",
    "VERSION OK",
    "REPORT LIMIT OK",
    "REPORT UTF8 OK",
    "NOTIFY LIMIT OK",
    "NOTIFY NUL OK",
    "ALLOC LIMIT OK",
    "HEAP CLEANUP OK",
    "SEEK RANGE OK",
    "SIZE RANGE OK",
    "SHORT READ OK",
    "TIME RANGE OK",
    "ELAPSED OK",
    "FAILURE IDS OK",
    "RECOVERY OK",
    "SUMMARY OK",
    "PATH COMPONENT OK",
    "PATH BYTES OK",
    "PRIVATE DIR OK",
    "MISSING FILE OK",
    "EXCLUSIVE OK",
    "SUBDIR OK",
    "MOVE OK",
    "TREE CLEANUP OK",
    "CURSOR OK",
    "EMPTY COPY OK",
    "BLOCK COPY OK",
    "PARTIAL COPY OK",
    "COPY OFFSET OK",
    "COPY LIMIT OK",
    "COPY INTEGRITY OK",
    "QUEUE EMPTY OK",
    "ZERO VALUE OK",
    "QUEUE FULL OK",
    "FIFO WRAP OK",
    "RECV TIMEOUT OK",
    "SEND TIMEOUT OK",
    "CHANNEL CLOSE OK",
    "DRAIN OK",
    "ZERO WAIT OK",
    "ATOMIC COUNT OK",
    "PRODUCER OK",
    "CONSUMER OK",
    "SHUTDOWN OK",
    "TWO PRODUCERS OK",
    "FIFO STRESS OK",
    "APP STACK OK",
    "NO SAMPLES OK",
    "ZERO SAMPLE OK",
    "MAX SAMPLE OK",
    "SUM OVERFLOW OK",
    "UTF8 NAME OK",
    "BLANK NAME OK",
    "NUL NAME OK",
    "CONTROL NAME OK",
    "EXACT FIT OK",
    "SHORT OUTPUT OK",
    "EMPTY OUTPUT OK",
    "DELIVERY ERROR OK",
    "REUSE BUFFER OK",
    "HEAP PARITY OK",
    "REF WORKER OK",
    "REF RESTART OK",
    "FRAME ENCODE OK",
    "FRAME EDGES OK",
    "SHORT FRAME OK",
    "FRAME MAGIC OK",
    "FRAME VERSION OK",
    "FRAME COUNT OK",
    "FRAME FILE OK",
    "THRESHOLD OK",
    "NO HITS OK",
    "MAX SUM OK",
    "REF DELIVERY OK",
    "REF CONFIG OK",
    "REFERENCE APP OK",
    "MEMORY QUERY OK",
    "DIRECT TOTAL OK",
    "DIRECT FREE OK",
    "LARGEST RANGE OK",
    "RANGE COUNT OK",
    "MEMORY ABI OK",
    "REPORT SIZE OK",
    "REPORT SHORT OK",
    "REPORT PREFIX OK",
    "REPORT SHM OK",
    "REPORT VIEWS OK",
    "REPORT RANGES OK",
    "REPORT COMMITTED OK",
    "REPORT NUL OK",
    "REPORT BOUNDS OK",
    "CREATE DIR OK",
    "DUPLICATE DIR OK",
    "CREATE FILE OK",
    "EXCLUSIVE FILE OK",
    "REOPEN FILE OK",
    "PERSIST BINARY OK",
    "PERSIST SEEK OK",
    "PERSIST APPEND OK",
    "PERSIST RESIZE OK",
    "RENAME FILE OK",
    "REMOVE FILE OK",
    "MISSING FILE OK",
    "NONEMPTY DIR OK",
    "RENAME DIR OK",
    "REMOVE DIR OK",
    "LOCK WRITE OK",
    "LOCK BUSY OK",
    "LOCK RELEASE OK",
    "SHARED READ OK",
    "WRITER BUSY OK",
    "WRITER EXCLUSIVE OK",
    "PERMIT LIMIT OK",
    "PERMIT RELEASE OK",
    "COND TIMEOUT OK",
    "COND SIGNAL OK",
    "BARRIER ARRIVE OK",
    "BARRIER READY OK",
    "ONCE INIT OK",
    "ONCE REENTRY OK",
    "SYNC WORKER OK",
    "BUILD PROFILE OK",
    "DIRECT CAPABILITY OK",
    "FLEX CONFIGURED OK",
    "FLEX AVAILABLE OK",
    "FLEX CONSISTENCY OK",
    "FLEX MAP OK",
    "FLEX UNMAP OK",
    "FLEX ALIGNMENT OK",
    "FLEX GROW OK",
    "FLEX REUSE OK",
    "FLEX INTEGRITY OK",
    "FLEX CONCURRENT OK",
    "CAPABILITY POLICY OK",
    "MEMORY DIAGNOSTIC OK",
    "CAPABILITY REPORT OK",
];

// Keep output independent of the heap, including during allocation failures.
const LINE_SIZE: usize = 320;
struct Line {
    bytes: [u8; LINE_SIZE],
    len: usize,
}

impl Line {
    fn new() -> Self { Self { bytes: [0; LINE_SIZE], len: 0 } }
    fn text(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.len]).unwrap_or("REPORT FAIL")
    }
}

impl core::fmt::Write for Line {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let end = self.len + s.len();
        self.bytes.get_mut(self.len..end).ok_or(core::fmt::Error)?.copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

#[derive(Default)]
struct Report {
    ok: usize,
    failed: usize,
    skipped: usize,
    unsupported: usize,
    ids: [usize; 5],
}

impl Report {
    fn record(&mut self, step: usize, blocked: bool, success: bool) {
        if blocked {
            self.skipped += 1;
        } else if success {
            self.ok += 1;
        } else {
            if let Some(slot) = self.ids.get_mut(self.failed) { *slot = step; }
            self.failed += 1;
        }
    }

    fn render(&self, quick: bool, elapsed_ms: Option<u128>, peak: usize) -> Line {
        use core::fmt::Write;
        let mut line = Line::new();
        let mode = if quick { "LOTE" } else { "TOTAL" };
        let _ = write!(line, "{} {} | OK {} | FALHAS {} | PULADAS {}",
            mode, self.ok + self.failed + self.skipped + self.unsupported, self.ok, self.failed, self.skipped);
        if self.unsupported > 0 { let _ = write!(line, " | N/A {}", self.unsupported); }
        if self.failed > 0 {
            let _ = write!(line, " | IDs");
            for id in self.ids.iter().take(self.failed) { let _ = write!(line, " {id:02}"); }
            if self.failed > self.ids.len() { let _ = line.write_str(" ..."); }
        }
        let _ = write!(line, " | v{VERSION} | ");
        if let Some(ms) = elapsed_ms { let _ = write!(line, "{ms}ms"); }
        else { let _ = line.write_str("N/D"); }
        let _ = write!(line, " | HEAP {peak}B");
        line
    }
}

fn pause() {
    for _ in 0..8 {
        unsafe { ps5_sys::usleep(500_000) };
    }
}

#[no_mangle]
pub extern "C" fn main(_: c_int, _: *mut *mut c_char, _: *mut *mut c_char) -> c_int {
    use core::fmt::Write;
    let quick = unsafe { suite_quick() } != 0;
    PEAK.store(BYTES.load(Relaxed), Relaxed);
    let mut snapshots = extension::Snapshots::new();
    let mut directory = directory::Directory::default();
    let mut tree = directory::Directory::default();
    let mut file_ops = file_ops::FileOps::default();
    let mut passed = [false; LABELS.len() + 1];
    let start = ps5_platform::time::Instant::now().ok();
    let first = if quick { LABELS.len() - 15 } else { 0 };
    let mode = match unsafe { suite_mode() } {
        1 => Mode::Grouped,
        2 => Mode::Silent,
        _ => Mode::Detailed,
    };
    let mut entries = [Entry::EMPTY; LABELS.len()];
    let mut pauses = 0;
    let mut unsafe_to_continue = false;
    for (i, label) in LABELS.iter().enumerate().skip(first) {
        let step = i + 1;
        let blocked = unsafe_to_continue || match step {
            13..=15 | 18..=21 | 53 | 79..=82 => !passed[step - 1],
            137..=140 => !passed[136] && !snapshots.unsupported,
            182 => !quick && !passed[136] && !snapshots.unsupported,
            184..=185 => !passed[183],
            145..=150 => !passed[144],
            83 => false, // Cleanup is safe even if creation or its notification failed.
            16 => !passed[12], // Still clean up after a failed write, list or rename.
            _ => false,
        };
        #[cfg(target_os = "linux")]
        unsafe { suite_begin_step(step as c_int) };
        let step_start = ps5_platform::time::Instant::now().ok();
        let result = match step {
            _ if blocked => Err("PULADA"),
            137..=140 if snapshots.unsupported => Err(extension::UNSUPPORTED),
            12..=16 => directory.check(step),
            78..=83 => tree.check(step),
            17..=21 => file_ops.check(step),
            _ => check(step, &mut snapshots),
        };
        let micros = step_start.and_then(|t| t.elapsed().ok())
            .and_then(|dt| u64::try_from(dt.as_micros()).ok());
        unsafe_to_continue |= unsafe { suite_join_failed() };
        // A notification is never a functional prerequisite for later steps.
        passed[step] = !blocked && result.is_ok();
        entries[i] = Entry { result, blocked, delivery: "none", micros };
        if mode == Mode::Detailed || (!blocked && result.is_err() && result != Err(extension::UNSUPPORTED)) {
            let mut line = Line::new();
            let _ = write!(line, "[{:02}/{}] {}", step, LABELS.len(), result.err().unwrap_or(label));
            let sent = if step == 4 { raw_notify(line.text()) } else { notify(line.text()).is_ok() };
            entries[i].delivery = if sent { "sent" } else { "failed" };
            if !sent {
                let mut retry = Line::new();
                let _ = write!(retry, "[{:02}/{}] {}", step, LABELS.len(), result.err().unwrap_or("NOTIFY FAIL"));
                raw_notify(retry.text());
            }
            if mode == Mode::Detailed {
                pause();
                pauses += 1;
            }
        }
        if mode == Mode::Grouped && (step % 15 == 0 || step == LABELS.len()) {
            let begin = first.max(i - i % 15);
            let group = telemetry::totals(&entries[..step], begin);
            let mut line = Line::new();
            let _ = write!(line, "[{}-{}/{}] OK {} | FALHAS {} | PULADAS {}",
                begin + 1, step, LABELS.len(), group.ok, group.failed, group.skipped);
            if group.unsupported > 0 { let _ = write!(line, " | N/A {}", group.unsupported); }
            // The first group carries the raw SDK notification exercised by step 4.
            let raw = begin == 0;
            let sent = if raw { raw_notify(line.text()) } else { notify(line.text()).is_ok() };
            let target = if raw { 3 } else { i };
            if !sent {
                entries[target].delivery = "failed";
                raw_notify("GROUP NOTIFY FAIL");
            } else if entries[target].delivery == "none" {
                entries[target].delivery = "group";
            }
            pause();
            pauses += 1;
        }
    }
    let elapsed = start.and_then(|t| t.elapsed().ok()).map(|d| d.as_millis());
    let peak = PEAK.load(Relaxed);
    let persist = unsafe { suite_persist() } != 0;
    let archive = if persist { Archive::create() } else { None };
    let render = |report: &Report| {
        let mut text = report.render(quick, elapsed, peak);
        if persist {
            let _ = write!(text, " | ");
            let _ = snapshots.describe(&mut text);
        }
        if let Some(log) = &archive { let _ = write!(text, " | REF {}", log.id()); }
        text
    };
    let mut report = telemetry::totals(&entries, first);
    let summary = render(&report);
    // Silent full runs use their single summary for the raw step-4 call.
    let raw = mode == Mode::Silent && !quick;
    let sent = if raw { raw_notify(summary.text()) } else { notify(summary.text()).is_ok() };
    if raw {
        entries[3].delivery = if sent { "summary" } else { "failed" };
        if !sent { report = telemetry::totals(&entries, first); }
    }
    let summary_delivery = if sent { "sent" }
        else if raw_notify(render(&report).text()) { "retry" }
        else { "failed" };
    let saved = match archive {
        Some(log) => log.commit(Run {
            entries: &entries, first, mode, elapsed, pauses, peak, summary_delivery,
        }).is_ok(),
        None => !persist,
    };
    if !saved { raw_notify("REPORT FAIL SAVE"); }
    if report.failed > 0 { return report.ids[0] as c_int; }
    if summary_delivery == "failed" { return (LABELS.len() + 1) as c_int; }
    if !saved { return (LABELS.len() + 2) as c_int; }
    0
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    unsafe { abort() }
}
