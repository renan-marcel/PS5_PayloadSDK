//! Repeatable Linux measurements. No timing thresholds in correctness tests.
#![cfg(target_os = "linux")]

use ps5_platform::channel::Channel;
use std::{thread, time::{Duration, Instant}};

const WAIT: Duration = Duration::from_secs(5);
const COUNT: usize = 512;

fn cpu_us() -> u128 {
    let mut ts = ps5_sys::Timespec::default();
    // CLOCK_PROCESS_CPUTIME_ID on the Linux host includes all participating threads.
    assert_eq!(unsafe { ps5_sys::clock_gettime(2, &mut ts) }, 0);
    ts.tv_sec as u128 * 1_000_000 + ts.tv_nsec as u128 / 1_000
}

#[test]
#[ignore = "Run separately with --release --ignored --nocapture"]
fn channels() {
    println!("kind,run,operations,wall_us,cpu_us,p50_ns,p95_ns,p99_ns");
    for run in 1..=5 {
        let tx = Channel::<1>::new();
        let rx = Channel::<1>::new();
        let mut samples = [0u128; COUNT];
        thread::scope(|scope| {
            scope.spawn(|| {
                for i in 0..=COUNT {
                    assert_eq!(tx.recv_timeout(WAIT), Ok(i));
                    rx.send_timeout(i, WAIT).unwrap();
                }
            });
            tx.send_timeout(0, WAIT).unwrap();
            assert_eq!(rx.recv_timeout(WAIT), Ok(0));
            let cpu = cpu_us();
            let start = Instant::now();
            for (i, sample) in samples.iter_mut().enumerate() {
                let begin = Instant::now();
                tx.send_timeout(i + 1, WAIT).unwrap();
                assert_eq!(rx.recv_timeout(WAIT), Ok(i + 1));
                *sample = begin.elapsed().as_nanos();
            }
            let wall = start.elapsed().as_micros();
            let cost = cpu_us() - cpu;
            samples.sort_unstable();
            let p = |q: usize| samples[(COUNT * q).div_ceil(100) - 1];
            println!("pingpong,{run},{COUNT},{wall},{cost},{},{},{}", p(50), p(95), p(99));
        });

        let queue = Channel::<8>::new();
        let cpu = cpu_us();
        let start = Instant::now();
        thread::scope(|scope| {
            for source in 0..2 {
                let q = &queue;
                scope.spawn(move || {
                    for i in 0..COUNT {
                        q.send_timeout(i * 2 + source, WAIT).unwrap();
                    }
                });
            }
            let mut next = [0; 2];
            for _ in 0..2 * COUNT {
                let value = queue.recv_timeout(WAIT).unwrap();
                assert_eq!(value / 2, next[value % 2]);
                next[value % 2] += 1;
            }
            assert_eq!(next, [COUNT; 2]);
        });
        println!("two_producers,{run},{},{},{},,,", 2 * COUNT, start.elapsed().as_micros(), cpu_us() - cpu);
    }
}
