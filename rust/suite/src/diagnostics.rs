use crate::{Check, Line, Report, LIVE, VERSION};
use core::{fmt::Write, sync::atomic::Ordering::Relaxed, time::Duration};
use ps5_platform::{fs::{Error, TempFile}, heap::try_buffer, notify, time, NotifyError};

pub fn check(step: usize) -> Check {
    let valid = match step {
        61 => VERSION == ps5_platform::VERSION,
        62 => {
            let mut line = Line::new();
            let bytes = [b'x'; crate::LINE_SIZE];
            let full = core::str::from_utf8(&bytes).map_err(|_| "REPORT FAIL ASCII")?;
            line.write_str(full).is_ok() && line.write_str("!").is_err() && line.text() == full
        }
        63 => {
            let mut line = Line::new();
            let bytes = [b'a'; crate::LINE_SIZE - 1];
            let prefix = core::str::from_utf8(&bytes).map_err(|_| "REPORT FAIL ASCII")?;
            line.write_str(prefix).is_ok() && line.write_str("é").is_err()
                && line.write_str("!").is_ok() && line.text().ends_with('!')
        }
        64 => notify(core::str::from_utf8(&[b'x'; 3075]).map_err(|_| "NOTIFY FAIL ASCII")?) == Err(NotifyError::TooLong),
        65 => notify("ok\0hidden") == Err(NotifyError::InteriorNul),
        66 => try_buffer(usize::MAX).is_err(),
        67 => {
            let before = LIVE.load(Relaxed);
            let data = try_buffer(513).map_err(|_| "HEAP CLEANUP FAIL ALLOC")?;
            let zeroed = data.iter().all(|&b| b == 0);
            drop(data);
            zeroed && LIVE.load(Relaxed) == before
        }
        68..=70 => {
            let mut file = TempFile::new().map_err(|_| "DIAG FAIL CREATE")?;
            file.write_all(b"abc").map_err(|_| "DIAG FAIL WRITE")?;
            let ok = match step {
                68 => file.seek_to(u64::MAX) == Err(Error::Seek) && file.seek_end() == Ok(3),
                69 => file.set_len(u64::MAX) == Err(Error::Write) && file.seek_end() == Ok(3),
                _ => {
                    let mut buf = [0xff; 4];
                    file.rewind().map_err(|_| "DIAG FAIL SEEK")?;
                    file.read_exact(&mut buf) == Err(Error::UnexpectedEof) && buf == *b"abc\xff"
                }
            };
            file.close().map_err(|_| "DIAG FAIL CLOSE")?;
            ok
        }
        71 => time::sleep(Duration::MAX) == Err(time::Error::Range),
        72 => {
            let start = time::Instant::now().map_err(|_| "ELAPSED FAIL CLOCK")?;
            let wait = Duration::from_millis(2);
            time::sleep(wait).map_err(|_| "ELAPSED FAIL WAIT")?;
            start.elapsed().is_ok_and(|dt| dt >= wait)
        }
        73 => {
            let mut report = Report::default();
            for id in 61..=66 { report.record(id, false, false); }
            report.render(true, None, 0).text().contains("IDs 61 62 63 64 65 ... |")
        }
        74 => {
            let mut file = TempFile::new().map_err(|_| "RECOVERY FAIL CREATE")?;
            let mut buf = [0];
            file.read_exact(&mut buf) == Err(Error::UnexpectedEof)
                && file.write_all(b"R").is_ok() && file.rewind().is_ok()
                && file.read_exact(&mut buf).is_ok() && buf == *b"R"
        }
        75 => {
            let mut report = Report::default();
            report.record(1, false, false);
            report.record(2, true, false);
            report.record(3, false, true);
            report.render(false, Some(42), 513).text() == concat!(
                "TOTAL 3 | OK 1 | FALHAS 1 | PULADAS 1 | IDs 01 | v",
                env!("CARGO_PKG_VERSION"), " | 42ms | HEAP 513B")
        }
        _ => return Err("UNKNOWN STEP"),
    };
    valid.then_some(()).ok_or("DIAG FAIL CHECK")
}
