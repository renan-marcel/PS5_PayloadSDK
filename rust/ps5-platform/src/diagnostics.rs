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
    memory_detailed().map_err(|e| match e {
        MemoryError::Invalid => Error::Invalid,
        _ => Error::Unavailable,
    })
}

#[derive(Debug, PartialEq, Eq)]
pub enum MemoryError {
    ZeroTotal,
    Size(i64),
    Ranges,
    Invalid,
}

/// Distinguish a zero direct-memory total from size and range query failures.
pub fn memory_detailed() -> Result<MemoryStats, MemoryError> {
    let mut stats = MemoryStats::default();
    let mut total = 0;
    if !unsafe { ps5_sys::ps5_memory_query_ex(&mut stats, &mut total) } {
        return Err(match total {
            0 => MemoryError::ZeroTotal,
            n if n < 0 => MemoryError::Size(n),
            _ => MemoryError::Ranges,
        });
    }
    if total <= 0 || stats.total_bytes != total as u64
        || stats.free_bytes > stats.total_bytes || stats.largest_bytes > stats.free_bytes
        || (stats.free_ranges == 0) != (stats.free_bytes == 0)
        || (stats.largest_bytes == 0) != (stats.free_bytes == 0) {
        return Err(MemoryError::Invalid);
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

/// Flexible memory is a separate pool. Availability can change immediately.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlexibleMemory {
    pub configured: usize,
    pub available: usize,
}

/// Read both counters in bytes. Zero free bytes is a valid snapshot.
pub fn flexible_memory() -> Result<FlexibleMemory, Error> {
    let mut m = FlexibleMemory { configured: 0, available: 0 };
    if unsafe { ps5_sys::sceKernelConfiguredFlexibleMemorySize(&mut m.configured) } != 0
        || unsafe { ps5_sys::sceKernelAvailableFlexibleMemorySize(&mut m.available) } != 0 {
        return Err(Error::Unavailable);
    }
    if m.configured == 0 || m.available > m.configured { return Err(Error::Invalid); }
    Ok(m)
}
