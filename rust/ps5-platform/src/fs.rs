//! Temporary files using the SDK's mkstemp/unlink convention.
use core::ffi::c_int;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Create,
    Unlink,
    Write,
    Seek,
    Read,
    UnexpectedEof,
    Close,
}

/// Owns a single descriptor. Its directory entry is removed before any data is written.
pub struct TempFile(c_int);

impl TempFile {
    pub fn new() -> Result<Self, Error> {
        Self::create(*b"/user/temp/rust-sdk-XXXXXX\0")
    }

    fn create<const N: usize>(mut name: [u8; N]) -> Result<Self, Error> {
        // Only fixed, writable, NUL-terminated templates reach mkstemp.
        let fd = unsafe { ps5_sys::mkstemp(name.as_mut_ptr().cast()) };
        if fd < 0 {
            return Err(Error::Create);
        }
        let file = Self(fd);
        if unsafe { ps5_sys::unlink(name.as_ptr().cast()) } != 0 {
            return Err(Error::Unlink);
        }
        Ok(file)
    }

    pub fn write_all(&mut self, mut data: &[u8]) -> Result<(), Error> {
        while !data.is_empty() {
            let n = unsafe { ps5_sys::write(self.0, data.as_ptr(), data.len()) };
            if n <= 0 {
                return Err(Error::Write);
            }
            data = &data[n as usize..];
        }
        Ok(())
    }

    pub fn rewind(&mut self) -> Result<(), Error> {
        self.seek_to(0)
    }

    pub fn seek_to(&mut self, position: u64) -> Result<(), Error> {
        const SEEK_SET: c_int = 0;
        let offset = i64::try_from(position).map_err(|_| Error::Seek)?;
        let actual = unsafe { ps5_sys::lseek(self.0, offset, SEEK_SET) };
        (actual == offset).then_some(()).ok_or(Error::Seek)
    }

    pub fn seek_end(&mut self) -> Result<u64, Error> {
        const SEEK_END: c_int = 2;
        let end = unsafe { ps5_sys::lseek(self.0, 0, SEEK_END) };
        u64::try_from(end).map_err(|_| Error::Seek)
    }

    /// Change the file length without moving the cursor.
    pub fn set_len(&mut self, size: u64) -> Result<(), Error> {
        let length = i64::try_from(size).map_err(|_| Error::Write)?;
        let rc = unsafe { ps5_sys::ftruncate(self.0, length) };
        (rc == 0).then_some(()).ok_or(Error::Write)
    }

    pub fn read(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        let n = unsafe { ps5_sys::read(self.0, buf.as_mut_ptr(), buf.len()) };
        usize::try_from(n).map_err(|_| Error::Read)
    }

    /// Fill the complete slice, including when the OS returns partial reads.
    pub fn read_exact(&mut self, mut buf: &mut [u8]) -> Result<(), Error> {
        while !buf.is_empty() {
            let n = self.read(buf)?;
            if n == 0 { return Err(Error::UnexpectedEof); }
            buf = &mut buf[n..];
        }
        Ok(())
    }

    pub fn close(self) -> Result<(), Error> {
        let fd = self.0;
        core::mem::forget(self); // Never retry close on a potentially reused descriptor.
        match unsafe { ps5_sys::close(fd) } {
            0 => Ok(()),
            _ => Err(Error::Close),
        }
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        unsafe { ps5_sys::close(self.0) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resize_and_seek_boundaries() {
        let mut f = TempFile::create(*b"/tmp/rust-sdk-XXXXXX\0").unwrap();
        assert_eq!(f.seek_to(u64::MAX), Err(Error::Seek));
        assert_eq!(f.set_len(u64::MAX), Err(Error::Write));
        f.write_all(b"1234").unwrap();
        f.set_len(2).unwrap();
        assert_eq!(f.seek_end(), Ok(2));
        f.seek_to(1).unwrap();
        let mut buf = [0; 2];
        assert_eq!(f.read(&mut buf), Ok(1));
        assert_eq!(buf[0], b'2');
    }

    #[test]
    fn binary_roundtrip_and_eof() {
        let mut file = TempFile::create(*b"/tmp/rust-sdk-XXXXXX\0").unwrap();
        file.write_all(&[]).unwrap();
        file.write_all(b"A\0B").unwrap();
        file.rewind().unwrap();
        let mut buf = [0; 2];
        assert_eq!(file.read(&mut buf), Ok(2));
        assert_eq!(buf, *b"A\0");
        assert_eq!(file.read(&mut buf), Ok(1));
        assert_eq!(buf[0], b'B');
        assert_eq!(file.read(&mut buf), Ok(0));
        assert_eq!(file.read_exact(&mut []), Ok(()));
        assert_eq!(file.read_exact(&mut buf), Err(Error::UnexpectedEof));
        file.rewind().unwrap();
        file.read_exact(&mut buf).unwrap();
        assert_eq!(buf, *b"A\0");
        file.close().unwrap();
    }
}
