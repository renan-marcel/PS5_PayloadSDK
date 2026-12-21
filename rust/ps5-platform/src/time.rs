//! Relative waits and monotonic timestamps for the SDK and Linux test host.
use core::time::Duration;
use ps5_sys::Timespec;

/// Monotonic instant, independent of wall clock corrections.
#[derive(Clone, Copy, Debug, PartialOrd, Ord, PartialEq, Eq)]
pub struct Instant(Duration);

impl Instant {
    pub fn now() -> Result<Self, Error> { monotonic().map(Self) }

    pub fn elapsed(self) -> Result<Duration, Error> {
        monotonic()?.checked_sub(self.0).ok_or(Error::Range)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Clock,
    Range,
    Sleep,
}

fn decode(ts: Timespec) -> Result<Duration, Error> {
    if ts.tv_sec < 0 || !(0..1_000_000_000).contains(&ts.tv_nsec) {
        return Err(Error::Range);
    }
    Ok(Duration::new(ts.tv_sec as u64, ts.tv_nsec as u32))
}

/// Time since the Unix epoch according to the system clock.
pub fn realtime() -> Result<Duration, Error> {
    let mut ts = Timespec::default();
    if unsafe { ps5_sys::clock_gettime(0, &mut ts) } != 0 {
        return Err(Error::Clock);
    }
    decode(ts)
}

pub fn resolution() -> Result<Duration, Error> {
    let mut ts = Timespec::default();
    if unsafe { ps5_sys::clock_getres(ps5_sys::CLOCK_MONOTONIC, &mut ts) } != 0 {
        return Err(Error::Clock);
    }
    decode(ts)
}

/// Read elapsed time from an unspecified origin. Only differences are meaningful.
pub fn monotonic() -> Result<Duration, Error> {
    let mut ts = Timespec::default();
    if unsafe { ps5_sys::clock_gettime(ps5_sys::CLOCK_MONOTONIC, &mut ts) } != 0 {
        return Err(Error::Clock);
    }
    decode(ts)
}

/// A signal interrupting this single wait is reported as a sleep error.
pub fn sleep(duration: Duration) -> Result<(), Error> {
    let ts = Timespec {
        tv_sec: duration.as_secs().try_into().map_err(|_| Error::Range)?,
        tv_nsec: duration.subsec_nanos().into(),
    };
    if unsafe { ps5_sys::nanosleep(&ts, core::ptr::null_mut()) } != 0 {
        return Err(Error::Sleep);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_times() {
        for (tv_sec, tv_nsec) in [(-1, 0), (0, -1), (0, 1_000_000_000)] {
            assert_eq!(decode(Timespec { tv_sec, tv_nsec }), Err(Error::Range));
        }
        assert_eq!(sleep(Duration::MAX), Err(Error::Range));
    }

    #[test]
    fn reads_monotonic_interval() {
        let instant = Instant::now().unwrap();
        let start = monotonic().unwrap();
        sleep(Duration::from_millis(2)).unwrap();
        assert!(instant.elapsed().unwrap() >= Duration::from_millis(2));
        assert!(monotonic().unwrap() >= start + Duration::from_millis(2));
    }
}
