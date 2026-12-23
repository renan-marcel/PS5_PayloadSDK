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

/// Direct memory in bytes, as the kernel reports it to this process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirectMemory {
    /// `None` when the console gives the process no total, as in a payload.
    /// Allocation can still work there, from the small pool the other fields describe.
    pub total: Option<u64>,
    pub free: u64,
    pub largest: u64,
    pub ranges: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectError {
    /// The size query answered this negative value.
    Size(i64),
    /// The kernel refused a range search with this code.
    Ranges(i32),
    /// Too many free ranges to read them all.
    Incomplete,
    Invalid,
}

/// The two pools are read separately: one can fail and the other hold.
#[derive(Debug, PartialEq, Eq)]
pub struct MemoryInfo {
    pub direct: Result<DirectMemory, DirectError>,
    pub flexible: Result<FlexibleMemory, Error>,
}

/// Read both pools, in a title or in a payload. Reserves nothing, so allocation can still fail.
pub fn memory_info() -> MemoryInfo {
    let mut raw = ps5_sys::MemoryInfo::default();
    // False only repeats what the statuses in raw say.
    unsafe { ps5_sys::ps5_memory_info_query(&mut raw) };
    decode(&raw)
}

fn decode(raw: &ps5_sys::MemoryInfo) -> MemoryInfo {
    MemoryInfo { direct: decode_direct(raw), flexible: decode_flexible(raw) }
}

fn decode_direct(raw: &ps5_sys::MemoryInfo) -> Result<DirectMemory, DirectError> {
    match raw.direct_status {
        ps5_sys::PS5_MEMORY_OK => {}
        ps5_sys::PS5_MEMORY_SIZE_ERROR => return Err(DirectError::Size(raw.direct_total)),
        ps5_sys::PS5_MEMORY_RANGE_ERROR => return Err(DirectError::Ranges(raw.direct_result)),
        ps5_sys::PS5_MEMORY_INCOMPLETE => return Err(DirectError::Incomplete),
        _ => return Err(DirectError::Invalid),
    }
    let total = u64::try_from(raw.direct_total).map_err(|_| DirectError::Invalid)?;
    let memory = DirectMemory {
        total: (total != 0).then_some(total),
        free: raw.direct_free,
        largest: raw.direct_largest,
        ranges: raw.direct_ranges,
    };
    if memory.total.is_some_and(|total| memory.free > total) || memory.largest > memory.free
        || (memory.ranges == 0) != (memory.free == 0)
        || (memory.largest == 0) != (memory.free == 0) {
        return Err(DirectError::Invalid);
    }
    Ok(memory)
}

fn decode_flexible(raw: &ps5_sys::MemoryInfo) -> Result<FlexibleMemory, Error> {
    if raw.flexible_configured_result != 0 || raw.flexible_available_result != 0 {
        return Err(Error::Unavailable);
    }
    let size = |bytes| usize::try_from(bytes).map_err(|_| Error::Invalid);
    let memory = FlexibleMemory {
        configured: size(raw.flexible_configured)?,
        available: size(raw.flexible_available)?,
    };
    if memory.configured == 0 || memory.available > memory.configured { return Err(Error::Invalid); }
    Ok(memory)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ps5_sys::MemoryInfo as Raw;

    // What a 13.60 payload answers, then one field changed at a time.
    fn payload() -> Raw {
        Raw { direct_total: 0, direct_free: 96, direct_largest: 64, direct_ranges: 2,
            flexible_configured: 448, flexible_available: 403, ..Raw::default() }
    }

    #[test]
    fn payload_has_no_total_but_has_ranges() {
        let info = decode(&payload());
        assert_eq!(info.direct, Ok(DirectMemory { total: None, free: 96, largest: 64, ranges: 2 }));
        assert_eq!(info.flexible, Ok(FlexibleMemory { configured: 448, available: 403 }));
    }

    #[test]
    fn title_has_a_total_and_may_have_nothing_free() {
        let title = Raw { direct_total: 128, ..payload() };
        assert_eq!(decode(&title).direct.unwrap().total, Some(128));
        let full = Raw { direct_free: 0, direct_largest: 0, direct_ranges: 0, ..title };
        assert_eq!(decode(&full).direct, Ok(DirectMemory { total: Some(128), free: 0, largest: 0, ranges: 0 }));
    }

    #[test]
    fn each_failure_is_named_and_leaves_the_other_pool() {
        for (status, code, total, error) in [
            (ps5_sys::PS5_MEMORY_SIZE_ERROR, 0, -7, DirectError::Size(-7)),
            (ps5_sys::PS5_MEMORY_RANGE_ERROR, -9, 128, DirectError::Ranges(-9)),
            (ps5_sys::PS5_MEMORY_INCOMPLETE, 0, 128, DirectError::Incomplete),
            (ps5_sys::PS5_MEMORY_INVALID, 0, 128, DirectError::Invalid),
            (99, 0, 128, DirectError::Invalid),
        ] {
            let raw = Raw { direct_status: status, direct_result: code, direct_total: total, ..payload() };
            let info = decode(&raw);
            assert_eq!(info.direct, Err(error));
            assert!(info.flexible.is_ok());
        }
        for raw in [Raw { flexible_configured_result: -1, ..payload() },
            Raw { flexible_available_result: -1, ..payload() }] {
            assert_eq!(decode(&raw).flexible, Err(Error::Unavailable));
            assert!(decode(&raw).direct.is_ok());
        }
    }

    #[test]
    fn incoherent_counts_are_refused() {
        for raw in [
            Raw { direct_total: 95, ..payload() },
            Raw { direct_largest: 97, ..payload() },
            Raw { direct_largest: 0, ..payload() },
            Raw { direct_ranges: 0, ..payload() },
            Raw { direct_free: 0, direct_largest: 0, ..payload() },
        ] {
            assert_eq!(decode(&raw).direct, Err(DirectError::Invalid));
        }
        for raw in [Raw { flexible_configured: 0, flexible_available: 0, ..payload() },
            Raw { flexible_available: 449, ..payload() }] {
            assert_eq!(decode(&raw).flexible, Err(Error::Invalid));
        }
    }
}
