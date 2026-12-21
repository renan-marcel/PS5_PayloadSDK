//! Type-check the v0.9 candidate API as an external consumer without calling PS5 symbols.
use core::time::Duration;
use ps5_platform::{channel, fs, heap, notify, thread, time, NotifyError};

#[test]
fn public_signatures() {
    let _: fn(&str) -> Result<(), NotifyError> = notify;
    let _: fn() -> heap::HeapStats = heap::stats;
    let _: fn() = heap::trim;
    fn allocator<T: core::alloc::GlobalAlloc>() {}
    allocator::<heap::Ps5Heap>();
    #[cfg(feature = "alloc")]
    let _: fn(usize) -> Result<Vec<u8>, std::collections::TryReserveError> = heap::try_buffer;

    type File = fs::TempFile;
    type Io<T> = Result<T, fs::Error>;
    let _: fn(&str, usize) -> bool = fs::valid_component;
    let _: fn() -> Io<File> = File::new;
    let _: fn(&mut File, &[u8]) -> Io<()> = File::write_all;
    let _: fn(&mut File, &mut [u8]) -> Io<usize> = File::read;
    let _: fn(&mut File, &mut [u8]) -> Io<()> = File::read_exact;
    let _: fn(&mut File, &mut File, &mut [u8]) -> Io<u64> = File::copy_to;
    let _: fn(&mut File) -> Io<()> = File::rewind;
    let _: fn(&File) -> Io<u64> = File::position;
    let _: fn(&mut File, u64) -> Io<()> = File::seek_to;
    let _: fn(&mut File) -> Io<u64> = File::seek_end;
    let _: fn(&mut File, u64) -> Io<()> = File::set_len;
    let _: fn(File) -> Io<()> = File::close;

    type Q = channel::Channel<4>;
    type Msg<T> = Result<T, channel::Error>;
    let _: fn() -> Q = Q::new;
    let _: fn(&Q, usize) -> Msg<()> = Q::try_send;
    let _: fn(&Q) -> Msg<usize> = Q::try_recv;
    let _: fn(&Q) -> Msg<()> = Q::try_close;
    let _: fn(&Q, usize, Duration) -> Msg<()> = Q::send_timeout;
    let _: fn(&Q, Duration) -> Msg<usize> = Q::recv_timeout;
    let _: fn(&'static fn()) -> Result<thread::Worker, thread::Error> = thread::spawn;
    let _: fn(thread::Worker) -> Result<(), thread::Error> = thread::Worker::join;

    type Clock<T> = Result<T, time::Error>;
    let _: fn() -> Clock<time::Instant> = time::Instant::now;
    let _: fn(time::Instant) -> Clock<Duration> = time::Instant::elapsed;
    let _: fn() -> Clock<Duration> = time::monotonic;
    let _: fn() -> Clock<Duration> = time::realtime;
    let _: fn() -> Clock<Duration> = time::resolution;
    let _: fn(Duration) -> Clock<()> = time::sleep;
}
