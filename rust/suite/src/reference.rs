#[path = "../../reference/src/samples.rs"]
mod samples;
use samples::*;

const EXPECTED: Frame = [6, 14, 22, 30];
const MESSAGE: &str = "Rust | N 4 | SUM 72 | >= 20 | HITS 2";

pub fn check(step: usize) -> crate::Check {
    let mut wire = encode(EXPECTED);
    let ok = match step {
        121 => collect()? == EXPECTED,
        122 => collect()? == EXPECTED && collect()? == EXPECTED,
        123 => wire == *b"RS\x01\x04\x06\0\x0e\0\x16\0\x1e\0",
        124 => {
            let edges = [0, 255, 256, u16::MAX];
            let bytes = encode(edges);
            bytes[8..10] == [0, 1] && decode(&bytes)? == edges
        }
        125 => decode(&wire[..11]) == Err("REF FAIL SIZE"),
        126 => {
            wire[0] = 0;
            decode(&wire) == Err("REF FAIL MAGIC")
        }
        127 => {
            wire[2] = 2;
            decode(&wire) == Err("REF FAIL VERSION")
        }
        128 => {
            wire[3] = 5;
            decode(&wire) == Err("REF FAIL COUNT")
        }
        129 => roundtrip(EXPECTED)? == EXPECTED,
        130 => report(EXPECTED, 22)?.as_str() == "Rust | N 4 | SUM 72 | >= 22 | HITS 2",
        131 => report(EXPECTED, 31)?.as_str() == "Rust | N 4 | SUM 72 | >= 31 | HITS 0",
        132 => report([u16::MAX; 4], u16::MAX)?.as_str()
            == "Rust | N 4 | SUM 262140 | >= 65535 | HITS 4",
        133 => match run(20, |_| false) {
            Err("REF FAIL DELIVERY") => true,
            Err(e) => return Err(e),
            Ok(()) => false,
        },
        134 => {
            run(0, |s| s == "Rust | N 4 | SUM 72 | >= 0 | HITS 4")?;
            run(30, |s| s == "Rust | N 4 | SUM 72 | >= 30 | HITS 1")?;
            true
        }
        135 => {
            run(20, |s| s == MESSAGE)?;
            true
        }
        _ => return Err("REF FAIL STEP"),
    };
    ok.then_some(()).ok_or("REF FAIL CHECK")
}
