//! SDK snapshots. Counters can change immediately after collection.
pub use ps5_sys::MemoryStats;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Unavailable,
    Invalid,
    /// Required capacity includes the trailing NUL.
    TooSmall(usize),
}

/// Query direct and flexible memory without treating failed queries as zero.
pub fn memory() -> Result<MemoryStats, Error> {
    let mut stats = MemoryStats::default();
    if !unsafe { ps5_sys::ps5_memory_query(&mut stats) } {
        return Err(Error::Unavailable);
    }
    if stats.free_bytes > stats.total_bytes || stats.largest_bytes > stats.free_bytes
        || (stats.free_ranges == 0) != (stats.free_bytes == 0)
        || (stats.largest_bytes == 0) != (stats.free_bytes == 0) {
        return Err(Error::Invalid);
    }
    Ok(stats)
}

/// Format live platform counters in caller-owned storage. Discard the buffer on error.
pub fn report(buf: &mut [u8]) -> Result<&str, Error> {
    let ptr = if buf.is_empty() { core::ptr::null_mut() } else { buf.as_mut_ptr().cast() };
    let n = unsafe { ps5_sys::ps5_platform_report(ptr, buf.len()) };
    let len = usize::try_from(n).map_err(|_| Error::Unavailable)?;
    if len >= buf.len() {
        return Err(Error::TooSmall(len + 1));
    }
    if buf[len] != 0 {
        return Err(Error::Invalid);
    }
    core::str::from_utf8(&buf[..len]).map_err(|_| Error::Invalid)
}
