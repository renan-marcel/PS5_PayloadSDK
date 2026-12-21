use crate::Check;
use core::{sync::atomic::{AtomicBool, AtomicUsize, Ordering::*}, time::Duration};
use ps5_platform::{channel::{Channel, Error::*}, thread::{self, Worker}, time};

const WAIT: Duration = Duration::from_secs(2);
const SHORT: Duration = Duration::from_millis(3);

fn start<F: Fn() + Sync + 'static>(task: &'static F) -> Result<Worker, &'static str> {
    thread::spawn(task).map_err(|_| "QUEUE FAIL CREATE")
}

fn finish(worker: Worker) -> Check {
    worker.join().map_err(|_| "QUEUE FAIL JOIN")
}

fn finish_pair(first: Worker, second: Result<Worker, &'static str>) -> Check {
    let first_result = finish(first);
    let second_result = second.and_then(finish);
    first_result.and(second_result)
}

pub fn check(step: usize) -> Check {
    let q = Channel::<2>::new();
    let ok = match step {
        91 => q.try_recv() == Err(Empty),
        92 => q.try_send(0).is_ok() && q.try_recv() == Ok(0),
        93 => q.try_send(1).is_ok() && q.try_send(2).is_ok() && q.try_send(3) == Err(Full)
            && q.try_recv() == Ok(1) && q.try_recv() == Ok(2),
        94 => q.try_send(0).is_ok() && (1..=128).all(|i| {
            q.try_send(i).is_ok() && q.try_recv() == Ok(i - 1)
        }) && q.try_recv() == Ok(128),
        95 => {
            let t = time::Instant::now().map_err(|_| "QUEUE FAIL CLOCK")?;
            q.recv_timeout(SHORT) == Err(Timeout) && t.elapsed().is_ok_and(|d| d >= SHORT)
        }
        96 => q.try_send(1).is_ok() && q.try_send(2).is_ok()
            && q.send_timeout(3, SHORT) == Err(Timeout) && q.try_recv() == Ok(1),
        97 => q.try_close().is_ok() && q.try_close().is_ok() && q.try_send(1) == Err(Closed),
        98 => q.try_send(usize::MAX).is_ok() && q.try_close().is_ok()
            && q.try_recv() == Ok(usize::MAX) && q.recv_timeout(WAIT) == Err(Closed),
        99 => q.send_timeout(42, Duration::ZERO).is_ok()
            && q.recv_timeout(Duration::ZERO) == Ok(42) && q.recv_timeout(Duration::ZERO) == Err(Timeout),
        100 => {
            static COUNT: AtomicUsize = AtomicUsize::new(0);
            fn increment() { for _ in 0..1024 { COUNT.fetch_add(1, Relaxed); } }
            let first = start(&increment)?;
            let second = start(&increment);
            finish_pair(first, second)?;
            COUNT.load(Relaxed) == 2048
        }
        101 => {
            static MAIL: Channel<1> = Channel::new();
            let producer = start(&|| { let _ = MAIL.send_timeout(17, WAIT); })?;
            let value = MAIL.recv_timeout(WAIT);
            finish(producer)?;
            value == Ok(17)
        }
        102 => {
            static MAIL: Channel<1> = Channel::new();
            static ACK: AtomicBool = AtomicBool::new(false);
            let consumer = start(&|| { ACK.store(MAIL.recv_timeout(WAIT) == Ok(23), Release); })?;
            let sent = MAIL.send_timeout(23, WAIT);
            finish(consumer)?;
            sent.is_ok() && ACK.load(Acquire)
        }
        103 => {
            static MAIL: Channel<1> = Channel::new();
            static STOPPED: AtomicBool = AtomicBool::new(false);
            let worker = start(&|| { STOPPED.store(MAIL.recv_timeout(WAIT) == Err(Closed), Release); })?;
            for _ in 0..100 {
                if MAIL.try_close().is_ok() { break; }
                let _ = time::sleep(Duration::from_millis(1));
            }
            finish(worker)?;
            STOPPED.load(Acquire)
        }
        104 => {
            static MAIL: Channel<2> = Channel::new();
            let first = start(&|| { let _ = MAIL.send_timeout(1, WAIT); })?;
            let second = start(&|| { let _ = MAIL.send_timeout(2, WAIT); });
            finish_pair(first, second)?;
            matches!((MAIL.try_recv(), MAIL.try_recv()), (Ok(1), Ok(2)) | (Ok(2), Ok(1)))
        }
        105 => {
            static MAIL: Channel<8> = Channel::new();
            let sender = start(&|| {
                for i in 0..256 {
                    if MAIL.send_timeout(i, WAIT).is_err() { break; }
                }
            })?;
            let ordered = (0..256).all(|i| MAIL.recv_timeout(WAIT) == Ok(i));
            finish(sender)?;
            ordered && MAIL.try_recv() == Err(Empty)
        }
        _ => return Err("QUEUE FAIL STEP"),
    };
    ok.then_some(()).ok_or("QUEUE FAIL DATA")
}
