//! Fixed-size records independent of the Rust heap under test.
use crate::{Check, LABELS, Report, VERSION};
use arrayvec::ArrayString;
use core::{ffi::CStr, fmt::Write};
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

const ROOT: &[u8; 28] = b"/user/temp/rust-suite-XXXXXX";
const REVISION: &str = match option_env!("SDK_REVISION") {
    Some(value) => value,
    None => "unknown",
};

pub struct Archive {
    dir: [u8; ROOT.len() + 1],
    committed: bool,
}

impl Archive {
    pub fn create() -> Option<Self> {
        let mut dir = [0; ROOT.len() + 1];
        dir[..ROOT.len()].copy_from_slice(ROOT);
        if unsafe { ps5_sys::mkdtemp(dir.as_mut_ptr().cast()) }.is_null() {
            return None;
        }
        Some(Self { dir, committed: false })
    }

    pub fn id(&self) -> &str {
        core::str::from_utf8(&self.dir[ROOT.len()-6..ROOT.len()]).unwrap_or("unknown")
    }

    fn path(&self, file: &[u8]) -> [u8; 48] {
        let mut path = [0; 48];
        path[..ROOT.len()].copy_from_slice(&self.dir[..ROOT.len()]);
        path[ROOT.len()..ROOT.len()+file.len()].copy_from_slice(file);
        path
    }

    pub fn commit(mut self, run: Run<'_>) -> Result<(), ()> {
        let tmp = self.path(b"/pending");
        let dst = self.path(b"/report.csv");
        let tmp = CStr::from_bytes_until_nul(&tmp).map_err(|_| ())?;
        let dst = CStr::from_bytes_until_nul(&dst).map_err(|_| ())?;
        let mut file = fs::File::create_new(tmp).map_err(|_| ())?;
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
        fs::rename(tmp, dst).map_err(|_| ())?;
        self.committed = true;
        Ok(())
    }
}

impl Drop for Archive {
    fn drop(&mut self) {
        if self.committed { return; }
        let tmp = self.path(b"/pending");
        unsafe {
            ps5_sys::unlink(tmp.as_ptr().cast());
            ps5_sys::rmdir(self.dir.as_ptr().cast());
        }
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
