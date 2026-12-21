use crate::Check;
use ps5_platform::fs::{valid_component, Error, TempFile};

pub fn check(step: usize) -> Check {
    let ok = match step {
        76 => ["", ".", "..", "a/b", "/root", "x\0y"].iter().all(|s| !valid_component(s, 255))
            && valid_component("data.bin", 255),
        77 => valid_component("é.bin", 6) && !valid_component("é.bin", 5),
        84..=90 => copy_check(step).map_err(|err| match err {
            Error::Create => "COPY FAIL CREATE",
            Error::Unlink => "COPY FAIL UNLINK",
            Error::Seek => "COPY FAIL SEEK",
            Error::Read | Error::UnexpectedEof => "COPY FAIL READ",
            Error::Write => "COPY FAIL WRITE",
            Error::Close => "COPY FAIL CLOSE",
        })?,
        _ => return Err("STORAGE FAIL STEP"),
    };
    ok.then_some(()).ok_or("STORAGE FAIL DATA")
}

fn copy_check(step: usize) -> Result<bool, Error> {
    let mut src = TempFile::new()?;
    let mut dst = TempFile::new()?;
    let mut block = [0; 64];
    let ok = match step {
        84 => {
            src.write_all(b"abcd")?;
            src.seek_to(2)?;
            src.position()? == 2 && src.read(&mut block)? == 2
                && &block[..2] == b"cd" && src.position()? == 4
        }
        85 => src.copy_to(&mut dst, &mut block)? == 0 && dst.seek_end()? == 0,
        86..=87 => {
            let len = if step == 86 { 128 } else { 135 };
            let data = core::array::from_fn::<_, 135, _>(|i| i as u8);
            src.write_all(&data[..len])?;
            src.rewind()?;
            let copied = src.copy_to(&mut dst, &mut block)?;
            dst.rewind()?;
            let mut out = [0; 135];
            dst.read_exact(&mut out[..len])?;
            copied == len as u64 && out[..len] == data[..len] && dst.read(&mut block)? == 0
        }
        88 => {
            src.write_all(b"_abc")?;
            dst.write_all(b"01234")?;
            src.seek_to(1)?;
            dst.seek_to(1)?;
            let copied = src.copy_to(&mut dst, &mut block)?;
            dst.rewind()?;
            dst.read_exact(&mut block[..5])?;
            copied == 3 && &block[..5] == b"0abc4"
        }
        89 => {
            src.write_all(b"test")?;
            src.rewind()?;
            src.copy_to(&mut dst, &mut []) == Err(Error::Read)
                && src.position()? == 0 && dst.position()? == 0
        }
        90 => {
            for i in 0..257 {
                block.fill(i as u8);
                src.write_all(&block)?;
            }
            src.rewind()?;
            let copied = src.copy_to(&mut dst, &mut block[..53])?;
            dst.rewind()?;
            for i in 0..257 {
                dst.read_exact(&mut block)?;
                if block != [i as u8; 64] { return Ok(false); }
            }
            copied == 257 * 64 && dst.read(&mut block)? == 0
        }
        _ => false,
    };
    src.close()?;
    dst.close()?;
    Ok(ok)
}
