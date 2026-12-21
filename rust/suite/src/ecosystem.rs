//! End-to-end no_std compatibility check for the final integration step.
use super::Check;
use arrayvec::ArrayVec;
use byteorder::{ByteOrder, LittleEndian};
use core::sync::atomic::{AtomicU32, Ordering};
use ps5_platform::{fs::TempFile, heap, thread};

static RESULT: AtomicU32 = AtomicU32::new(0);

fn compute() {
    let mut coordinates = ArrayVec::<f32, 2>::new();
    coordinates.push(core::hint::black_box(3.0));
    coordinates.push(core::hint::black_box(4.0));
    let length = libm::hypotf(coordinates[0], coordinates[1]);
    RESULT.store(length.to_bits(), Ordering::Release);
}

pub fn check() -> Check {
    RESULT.store(0, Ordering::Relaxed);
    let worker = thread::spawn(&compute).map_err(|_| "CRATES FAIL CREATE")?;
    worker.join().map_err(|_| "CRATES FAIL JOIN")?;
    let mut wire = heap::try_buffer(4).map_err(|_| "CRATES FAIL ALLOC")?;
    LittleEndian::write_u32(&mut wire, RESULT.load(Ordering::Acquire));
    if wire != [0, 0, 160, 64] {
        return Err("CRATES FAIL ENCODE");
    }
    let mut file = TempFile::new().map_err(|_| "CRATES FAIL CREATE FILE")?;
    file.write_all(&wire).map_err(|_| "CRATES FAIL WRITE")?;
    file.rewind().map_err(|_| "CRATES FAIL SEEK")?;
    wire.fill(0);
    file.read_exact(&mut wire).map_err(|_| "CRATES FAIL READ")?;
    file.close().map_err(|_| "CRATES FAIL CLOSE")?;
    (LittleEndian::read_f32(&wire) == 5.0).then_some(()).ok_or("CRATES FAIL DECODE")
}
