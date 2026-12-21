use super::Check;
use alloc::string::String;
use core::{fmt::Write, hint::black_box as input, str};

extern "C" {
    fn suite_sync(step: i32) -> i32;
}

pub fn check(step: usize) -> Check {
    let (passed, failure) = match step {
        27 => {
            let text = str::from_utf8(input(b"A\xc3\xa7\xf0\x9f\x8e\xae")).map_err(|_| "UTF8 FAIL")?;
            (text == "Aç🎮" && text.chars().count() == 3 && text.get(0..2).is_none(), "UTF8 FAIL")
        }
        28 => {
            let invalid = input([b'A', 0xc0, 0x80]);
            let truncated = input([0xe2, 0x82]);
            (str::from_utf8(&invalid).is_err_and(|e| e.valid_up_to() == 1 && e.error_len() == Some(1))
                && str::from_utf8(&truncated).is_err_and(|e| e.error_len().is_none()), "INVALID UTF8 FAIL")
        }
        29 => {
            let units = input([0x41, 0xe7, 0xd83c, 0xdfae]);
            ("Aç🎮".encode_utf16().eq(units)
                && char::decode_utf16(units).eq("Aç🎮".chars().map(Ok)), "UTF16 FAIL")
        }
        30 => (input("-2147483648").parse::<i32>() == Ok(i32::MIN)
            && input("4294967296").parse::<u32>().is_err()
            && u32::from_str_radix(input("FF"), 16) == Ok(255), "PARSE FAIL"),
        31 => {
            let mut text = String::new();
            text.try_reserve_exact(32).map_err(|_| "FORMAT FAIL ALLOC")?;
            (write!(text, "{}:{:04X}", input(-42), input(255)).is_ok() && text == "-42:00FF", "FORMAT FAIL")
        }
        32..=36 => {
            // C owns the opaque pthread and semaphore storage for the active ABI.
            let rc = unsafe { suite_sync(step as i32) };
            return match rc {
                0 => Ok(()),
                1 => Err("SYNC FAIL INIT"),
                2 => Err("SYNC FAIL OP"),
                3 => Err("SYNC FAIL CREATE"),
                4 => Err("SYNC FAIL JOIN"),
                _ => Err("SYNC FAIL DESTROY"),
            };
        }
        37 => ((input(1.25f32) + input(0.75)) * input(3.5) == 7.0, "F32 FAIL"),
        38 => ((input(1.0f64) + input(f64::EPSILON)) - 1.0 == f64::EPSILON, "F64 FAIL"),
        39 => (input(f32::NAN).is_nan() && input(f64::INFINITY).is_infinite()
            && (1.0 / input(-0.0f64)) == f64::NEG_INFINITY, "IEEE FAIL"),
        40 => (input(-3.75f64) as i32 == -3 && input(300.0f32) as u8 == 255
            && input(16_777_217u32) as f32 == 16_777_216.0, "CONVERT FAIL"),
        41 => {
            let a = input([1.5f32, -2.0, 0.5, 4.0]);
            let b = input([2.0f32, 3.0, 8.0, 0.25]);
            let sum: f32 = a.into_iter().zip(b).map(|(x, y)| x * y).sum();
            (sum == 2.0, "DOT PRODUCT FAIL")
        }
        _ => return Err("UNKNOWN STEP"),
    };
    passed.then_some(()).ok_or(failure)
}
