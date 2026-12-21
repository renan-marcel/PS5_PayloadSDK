use super::Check;
use ps5_platform::fs::TempFile;

#[derive(Default)]
pub struct FileOps(Option<TempFile>);

fn verify(file: &mut TempFile, expected: &[u8]) -> Check {
    let mut bytes = [0; 16];
    let mut used = 0;
    while used < expected.len() {
        let n = file.read(&mut bytes[used..expected.len()]).map_err(|_| "FILE FAIL READ")?;
        if n == 0 { return Err("FILE FAIL SHORT"); }
        used += n;
    }
    (&bytes[..used] == expected).then_some(()).ok_or("FILE FAIL DATA")
}

impl FileOps {
    pub fn check(&mut self, step: usize) -> Check {
        if step == 17 {
            let mut file = TempFile::new().map_err(|_| "SEEK FAIL CREATE")?;
            file.write_all(b"abcdefgh").map_err(|_| "SEEK FAIL WRITE")?;
            file.seek_to(3).map_err(|_| "SEEK FAIL OFFSET")?;
            verify(&mut file, b"def")?;
            self.0 = Some(file);
            return Ok(());
        }
        let file = self.0.as_mut().ok_or("FILE FAIL STATE")?;
        match step {
            18 => {
                file.seek_to(2).map_err(|_| "OVERWRITE FAIL SEEK")?;
                file.write_all(b"XY").map_err(|_| "OVERWRITE FAIL WRITE")?;
                file.rewind().map_err(|_| "OVERWRITE FAIL REWIND")?;
                verify(file, b"abXYefgh")
            }
            19 => {
                file.rewind().map_err(|_| "APPEND FAIL REWIND")?;
                if file.seek_end() != Ok(8) { return Err("APPEND FAIL SIZE"); }
                file.write_all(b"12").map_err(|_| "APPEND FAIL WRITE")?;
                file.rewind().map_err(|_| "APPEND FAIL REWIND")?;
                verify(file, b"abXYefgh12")
            }
            20 => {
                file.set_len(4).map_err(|_| "TRUNCATE FAIL RESIZE")?;
                if file.seek_end() != Ok(4) { return Err("TRUNCATE FAIL SIZE"); }
                file.rewind().map_err(|_| "TRUNCATE FAIL REWIND")?;
                verify(file, b"abXY")
            }
            21 => {
                let mut buf = [0; 4];
                if file.read(&mut buf) != Ok(0) { return Err("EOF FAIL END"); }
                file.seek_to(3).map_err(|_| "EOF FAIL SEEK")?;
                if file.read(&mut buf) != Ok(1) || buf[0] != b'Y' || file.read(&mut buf) != Ok(0) {
                    return Err("EOF FAIL PARTIAL");
                }
                self.0.take().ok_or("EOF FAIL STATE")?.close().map_err(|_| "EOF FAIL CLOSE")
            }
            _ => Err("FILE FAIL STEP"),
        }
    }
}
