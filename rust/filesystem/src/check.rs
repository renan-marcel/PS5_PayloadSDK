use ps5_platform::fs::{Error, TempFile};
pub fn check() -> Result<bool, Error> {
    let data = b"Rust\0PS5\xff";
    let mut file = TempFile::new()?;
    file.write_all(data)?;
    file.rewind()?;
    let mut buf = [0; 9];
    let mut used = 0;
    while used < buf.len() {
        let n = file.read(&mut buf[used..])?;
        if n == 0 {
            return Ok(false);
        }
        used += n;
    }
    let eof = file.read(&mut [0])? == 0;
    file.close()?;
    Ok(eof && &buf == data)
}
