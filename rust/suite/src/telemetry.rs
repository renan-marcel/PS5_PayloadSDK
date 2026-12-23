//! Fixed-size records independent of the Rust heap under test.
use crate::{paths::Path, Check, LABELS, Report, VERSION};
use arrayvec::ArrayString;
use core::fmt::Write;
use ps5_platform::fs;

#[derive(Clone, Copy, PartialEq)]
pub enum Mode { Detailed, Grouped, Silent }

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Detailed => "detailed",
            Self::Grouped => "grouped",
            Self::Silent => "silent",
        }
    }
}

#[derive(Clone, Copy)]
pub struct Entry {
    pub result: Check,
    pub blocked: bool,
    pub delivery: &'static str,
    pub micros: Option<u64>,
}

impl Entry {
    pub const EMPTY: Self = Self {
        result: Ok(()), blocked: false, delivery: "none", micros: None,
    };

    fn status(&self) -> &'static str {
        if self.result == Err(crate::extension::UNSUPPORTED) { "unsupported" }
        else if self.blocked { "skipped" }
        else if self.result.is_err() { "failed" }
        else { "ok" }
    }
}

pub fn totals(entries: &[Entry], first: usize) -> Report {
    let mut report = Report::default();
    for (index, entry) in entries.iter().enumerate().skip(first) {
        if entry.status() == "unsupported" && entry.delivery != "failed" {
            report.unsupported += 1;
            continue;
        }
        report.record(index + 1, entry.blocked, entry.result.is_ok() && entry.delivery != "failed");
    }
    report
}

const REVISION: &str = match option_env!("SDK_REVISION") {
    Some(value) => value,
    None => "unknown",
};

extern "C" {
    fn suite_publish(dir: *const core::ffi::c_char, file: *const core::ffi::c_char) -> core::ffi::c_int;
}

pub struct Archive {
    dir: Path,
    committed: bool,
}

impl Archive {
    pub fn create() -> Option<Self> {
        Some(Self { dir: Path::temp_dir(b"rust-suite")?, committed: false })
    }

    pub fn id(&self) -> &str { self.dir.id() }

    pub fn commit(mut self, run: Run<'_>) -> Result<(), ()> {
        let tmp = self.dir.join(b"/pending").ok_or(())?;
        let dst = self.dir.join(b"/report.csv").ok_or(())?;
        let mut file = fs::File::create_new(tmp.as_cstr()).map_err(|_| ())?;
        file.write_all(b"run,version,revision,mode,step,label,result,delivery,active_us,reason,elapsed_ms,planned_pause_ms,heap_peak_bytes,summary_delivery,total,profile\n").map_err(|_| ())?;
        for (index, entry) in run.entries.iter().enumerate().skip(run.first) {
            // Labels and reasons come only from the suite. Reject unescaped CSV fields.
            let reason = entry.result.err().unwrap_or("");
            let label = LABELS[index];
            if [label, reason, REVISION].iter().any(|s| s.contains([',', '"', '\r', '\n'])) {
                return Err(());
            }
            let mut row = ArrayString::<384>::new();
            write!(row, "{},{},{},{},{},{},{},{},", self.id(), VERSION, REVISION,
                run.mode.name(), index + 1, label, entry.status(), entry.delivery).map_err(|_| ())?;
            if let Some(us) = entry.micros { write!(row, "{us}").map_err(|_| ())?; }
            write!(row, ",{reason},").map_err(|_| ())?;
            if let Some(ms) = run.elapsed { write!(row, "{ms}").map_err(|_| ())?; }
            writeln!(row, ",{},{},{},{},{}", run.pauses * 4000, run.peak,
                run.summary_delivery, run.entries.len() - run.first, crate::extension::profile()).map_err(|_| ())?;
            file.write_all(row.as_bytes()).map_err(|_| ())?;
        }
        file.close().map_err(|_| ())?;
        fs::rename(tmp.as_cstr(), dst.as_cstr()).map_err(|_| ())?;
        self.committed = true;
        // Both paths are NUL-terminated. A report nobody can read is not saved.
        (unsafe { suite_publish(self.dir.as_ptr(), dst.as_ptr()) } == 1).then_some(()).ok_or(())
    }
}

impl Drop for Archive {
    fn drop(&mut self) {
        if self.committed { return; }
        if let Some(tmp) = self.dir.join(b"/pending") {
            let _ = fs::remove_file(tmp.as_cstr());
        }
        let _ = fs::remove_dir(self.dir.as_cstr());
    }
}

pub struct Run<'a> {
    pub entries: &'a [Entry],
    pub first: usize,
    pub mode: Mode,
    pub elapsed: Option<u128>,
    pub pauses: usize,
    pub peak: usize,
    pub summary_delivery: &'static str,
}
