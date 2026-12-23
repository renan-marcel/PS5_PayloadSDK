use core::ffi::{c_char, c_int};
use super::{paths::Path, Check};

extern "C" {
    fn suite_open(path: *const c_char, create: c_int) -> c_int;
    fn suite_entries(path: *const c_char) -> c_int;
    fn suite_expect_open_error(path: *const c_char, create: c_int) -> c_int;
    fn suite_mkdir(path: *const c_char) -> c_int;
}

const DATA: [&[u8]; 2] = [b"first", b"second"];

#[derive(Default)]
pub struct Directory {
    path: Option<Path>,
    owned: [bool; 3],
    subdir: bool,
    moved: bool,
}

impl Directory {
    fn join(&self, tail: &[u8]) -> Result<Path, &'static str> {
        self.path.and_then(|path| path.join(tail)).ok_or("DIRECTORY FAIL PATH")
    }

    fn child(&self, index: usize) -> Result<Path, &'static str> {
        self.join(&[b'/', b'a' + index as u8])
    }

    fn create(&mut self) -> Check {
        self.path = Path::temp_dir(b"rust-dir");
        self.path.map(|_| ()).ok_or("DIRECTORY FAIL CREATE")
    }

    fn transfer(&mut self, index: usize, data: &[u8], create: bool) -> Check {
        let path = self.child(index)?;
        self.transfer_path(&path, index, data, create)
    }

    fn transfer_path(&mut self, path: &Path, index: usize, data: &[u8], create: bool) -> Check {
        if data.len() > 16 { return Err("FILES FAIL RANGE"); }
        let fd = unsafe { suite_open(path.as_ptr(), create as c_int) };
        if fd < 0 { return Err("FILES FAIL OPEN"); }
        if create { self.owned[index] = true; }
        let mut buf = [0u8; 16];
        let mut offset = 0;
        let mut ok = true;
        while offset < data.len() {
            let n = if create {
                unsafe { ps5_sys::write(fd, data[offset..].as_ptr(), data.len() - offset) }
            } else {
                unsafe { ps5_sys::read(fd, buf[offset..].as_mut_ptr(), data.len() - offset) }
            };
            if n <= 0 { ok = false; break; }
            offset += n as usize;
        }
        if !create {
            ok &= &buf[..data.len()] == data && unsafe { ps5_sys::read(fd, buf.as_mut_ptr(), 1) } == 0;
        }
        if unsafe { ps5_sys::close(fd) } != 0 { return Err("FILES FAIL CLOSE"); }
        ok.then_some(()).ok_or("FILES FAIL DATA")
    }

    fn entries(&self, expected: c_int) -> Check {
        let dir = self.join(b"")?;
        let mask = unsafe { suite_entries(dir.as_ptr()) };
        if mask < 0 { return Err("LIST FAIL OPEN/READ"); }
        (mask == expected).then_some(()).ok_or("LIST FAIL NAMES")
    }

    fn nested(&self) -> Result<Path, &'static str> { self.join(b"/a/c") }

    pub fn check(&mut self, step: usize) -> Check {
        match step {
            12 | 78 => self.create(),
            13 => {
                self.transfer(0, DATA[0], true)?;
                self.transfer(1, DATA[1], true)
            }
            14 => self.entries(3),
            15 => {
                let (a, c) = (self.child(0)?, self.child(2)?);
                if unsafe { ps5_sys::rename(a.as_ptr(), c.as_ptr()) } != 0 {
                    return Err("RENAME FAIL");
                }
                self.owned = [false, true, true];
                self.entries(6)?;
                self.transfer(2, DATA[0], false)?;
                self.transfer(1, DATA[1], false)
            }
            16 | 83 => self.cleanup(),
            79 => (unsafe { suite_expect_open_error(self.child(1)?.as_ptr(), 0) } == 1)
                .then_some(()).ok_or("MISSING FAIL ERRNO"),
            80 => {
                self.transfer(1, DATA[1], true)?;
                if unsafe { suite_expect_open_error(self.child(1)?.as_ptr(), 1) } != 1 {
                    return Err("EXCLUSIVE FAIL ERRNO");
                }
                self.transfer(1, DATA[1], false)
            }
            81 => {
                self.subdir = unsafe { suite_mkdir(self.child(0)?.as_ptr()) } == 0;
                self.subdir.then_some(()).ok_or("SUBDIR FAIL CREATE")
            }
            82 => {
                let src = self.child(1)?;
                let dst = self.nested()?;
                if unsafe { ps5_sys::rename(src.as_ptr(), dst.as_ptr()) } != 0 {
                    return Err("MOVE FAIL RENAME");
                }
                self.owned[1] = false;
                self.moved = true;
                if unsafe { suite_expect_open_error(src.as_ptr(), 0) } != 1 {
                    return Err("MOVE FAIL SOURCE");
                }
                self.transfer_path(&dst, 1, DATA[1], false)
            }
            _ => Err("DIRECTORY FAIL STEP"),
        }
    }

    fn cleanup(&mut self) -> Check {
        let Some(root) = self.path else { return Ok(()); };
        if self.moved && unsafe { ps5_sys::unlink(self.nested()?.as_ptr()) } == 0 {
            self.moved = false;
        }
        if self.subdir && unsafe { ps5_sys::rmdir(self.child(0)?.as_ptr()) } == 0 {
            self.subdir = false;
        }
        for i in 0..3 {
            if self.owned[i] && unsafe { ps5_sys::unlink(self.child(i)?.as_ptr()) } == 0 {
                self.owned[i] = false;
            }
        }
        if self.owned.contains(&true) || self.moved { return Err("CLEANUP FAIL UNLINK"); }
        if self.subdir { return Err("CLEANUP FAIL SUBDIR"); }
        if unsafe { ps5_sys::rmdir(root.as_ptr()) } != 0 {
            return Err("CLEANUP FAIL RMDIR");
        }
        self.path = None;
        Ok(())
    }
}

impl Drop for Directory {
    fn drop(&mut self) {
        let _ = self.cleanup();
    }
}
