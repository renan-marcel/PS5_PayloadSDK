use ps5_samples::{entry, Args};
entry!(run);

use ps5_samples::line;
fn task() -> Result<(), i32> {
    let v = ps5_samples::sorted();
    line!(
        "{}: sorted vec: {} {} {} {} {}",
        file!(),
        v[0],
        v[1],
        v[2],
        v[3],
        v[4]
    );
    Err(42)
}
fn worker() {
    if let Err(code) = task() {
        line!("Caught exception: {code}");
    }
}
fn run(_: Args) -> i32 {
    line!("Hello, libcxx!");
    ps5_platform::thread::spawn(&worker)
        .and_then(|w| w.join())
        .is_err() as i32
}
