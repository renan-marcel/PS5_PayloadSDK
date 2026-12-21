//! Process four simulated readings, persist one frame and report the verified data.
use arrayvec::ArrayString;
use core::{fmt::Write, sync::atomic::{AtomicBool, Ordering}};
use ps5_platform::{channel::Channel, fs::TempFile, thread};

type Result<T> = core::result::Result<T, &'static str>;
pub type Frame = [u16; 4];
static VALUES: Channel<4> = Channel::new();
static ACTIVE: AtomicBool = AtomicBool::new(false);

fn produce() {
    for input in [3, 7, 11, 15] {
        if VALUES.try_send(input * 2).is_err() { break; }
    }
}

pub fn collect() -> Result<Frame> {
    if ACTIVE.swap(true, Ordering::Acquire) { return Err("REF FAIL BUSY"); }
    let worker = match thread::spawn(&produce) {
        Ok(handle) => handle,
        Err(_) => {
            ACTIVE.store(false, Ordering::Release);
            return Err("REF FAIL CREATE");
        }
    };
    // Do not reuse the static channel if the producer might still be active.
    worker.join().map_err(|_| "REF FAIL JOIN")?;
    let mut values = [0; 4];
    for value in &mut values {
        let Ok(n) = VALUES.try_recv() else {
            ACTIVE.store(false, Ordering::Release);
            return Err("REF FAIL QUEUE");
        };
        *value = n as u16;
    }
    ACTIVE.store(false, Ordering::Release);
    Ok(values)
}

pub fn encode(values: Frame) -> [u8; 12] {
    let mut bytes = [0; 12];
    bytes[..4].copy_from_slice(b"RS\x01\x04");
    for (dst, value) in bytes[4..].chunks_exact_mut(2).zip(values) {
        dst.copy_from_slice(&value.to_le_bytes());
    }
    bytes
}

pub fn decode(bytes: &[u8]) -> Result<Frame> {
    if bytes.len() != 12 { return Err("REF FAIL SIZE"); }
    if &bytes[..2] != b"RS" { return Err("REF FAIL MAGIC"); }
    if bytes[2] != 1 { return Err("REF FAIL VERSION"); }
    if bytes[3] != 4 { return Err("REF FAIL COUNT"); }
    let mut values = [0; 4];
    for (dst, src) in values.iter_mut().zip(bytes[4..].chunks_exact(2)) {
        *dst = u16::from_le_bytes([src[0], src[1]]);
    }
    Ok(values)
}

pub fn roundtrip(values: Frame) -> Result<Frame> {
    let mut file = TempFile::new().map_err(|_| "REF FAIL FILE")?;
    file.write_all(&encode(values)).map_err(|_| "REF FAIL WRITE")?;
    file.rewind().map_err(|_| "REF FAIL SEEK")?;
    let mut bytes = [0; 12];
    file.read_exact(&mut bytes).map_err(|_| "REF FAIL READ")?;
    if file.read(&mut [0]).map_err(|_| "REF FAIL READ")? != 0 { return Err("REF FAIL SIZE"); }
    file.close().map_err(|_| "REF FAIL CLOSE")?;
    let restored = decode(&bytes)?;
    if restored != values { return Err("REF FAIL DATA"); }
    Ok(restored)
}

pub fn report(values: Frame, threshold: u16) -> Result<ArrayString<80>> {
    let sum: u32 = values.iter().map(|&v| u32::from(v)).sum();
    let count = values.iter().filter(|&&v| v >= threshold).count();
    let mut text = ArrayString::new();
    write!(text, "Rust | N 4 | SUM {sum} | >= {threshold} | HITS {count}")
        .map_err(|_| "REF FAIL FORMAT")?;
    Ok(text)
}

pub fn run(threshold: u16, deliver: impl FnOnce(&str) -> bool) -> Result<()> {
    let restored = roundtrip(collect()?)?;
    let text = report(restored, threshold)?;
    deliver(&text).then_some(()).ok_or("REF FAIL DELIVERY")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_lengths_are_checked() {
        let mut bytes = [0; 16];
        bytes[..12].copy_from_slice(&encode([0, 1, 256, 65535]));
        for n in 0..=16 {
            assert_eq!(decode(&bytes[..n]).is_ok(), n == 12);
        }
    }

    #[test]
    fn consecutive_runs() {
        for _ in 0..8 { assert_eq!(collect(), Ok([6, 14, 22, 30])); }
    }
}
