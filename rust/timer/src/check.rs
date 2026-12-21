
use core::time::Duration;
use ps5_platform::time::{monotonic, sleep, Error};

pub fn check() -> Result<(), &'static str> {
    let now = || monotonic().map_err(|e| match e {
        Error::Range => "TIMER FAIL RANGE",
        _ => "TIMER FAIL CLOCK",
    });
    let mut previous = now()?;
    for _ in 0..3 {
        sleep(Duration::from_millis(50)).map_err(|_| "TIMER FAIL SLEEP")?;
        let current = now()?;
        let delta = current.checked_sub(previous).ok_or("TIMER FAIL BACKWARD")?;
        // Allow 1 ms for the clock's resolution. Scheduling delays may extend a wait.
        if delta < Duration::from_millis(49) {
            return Err("TIMER FAIL SHORT");
        }
        previous = current;
    }
    Ok(())
}
