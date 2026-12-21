use core::ffi::{c_char, c_int};
use super::Check;

extern "C" {
    fn suite_open(path: *const c_char, create: c_int) -> c_int;
    fn suite_entries(path: *const c_char) -> c_int;
}

const PREFIX: &[u8] = b"/user/temp/rust-dir-XXXXXX";
const N: usize = PREFIX.len();
const DATA: [&[u8]; 2] = [b"first", b"second"];

#[derive(Default)]
pub struct Directory {
    path: [u8; N + 3],
    active: bool,
    owned: [bool; 3],
}

impl Directory {
    fn child(&self, index: usize) -> [u8; N + 3] {
        let mut path = self.path;
        path[N] = b'/';
        path[N + 1] = b'a' + index as u8;
        path
    }

    fn create(&mut self) -> Check {
        self.path[..N].copy_from_slice(PREFIX);
        // The writable template ends in six Xs and a NUL.
        self.active = !unsafe { ps5_sys::mkdtemp(self.path.as_mut_ptr().cast()) }.is_null();
        self.active.then_some(()).ok_or("DIRECTORY FAIL CREATE")
    }

    fn transfer(&mut self, index: usize, data: &[u8], create: bool) -> Check {
        let path = self.child(index);
        let fd = unsafe { suite_open(path.as_ptr().cast(), create as c_int) };
        if fd < 0 { return Err("FILES FAIL OPEN"); }
        self.owned[index] = true;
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
        let mask = unsafe { suite_entries(self.path.as_ptr().cast()) };
        if mask < 0 { return Err("LIST FAIL OPEN/READ"); }
        (mask == expected).then_some(()).ok_or("LIST FAIL NAMES")
    }

    pub fn check(&mut self, step: usize) -> Check {
        match step {
            12 => self.create(),
            13 => {
                self.transfer(0, DATA[0], true)?;
                self.transfer(1, DATA[1], true)
            }
            14 => self.entries(3),
            15 => {
                let (a, c) = (self.child(0), self.child(2));
                if unsafe { ps5_sys::rename(a.as_ptr().cast(), c.as_ptr().cast()) } != 0 {
                    return Err("RENAME FAIL");
                }
                self.owned = [false, true, true];
                self.entries(6)?;
                self.transfer(2, DATA[0], false)?;
                self.transfer(1, DATA[1], false)
            }
            16 => self.cleanup(),
            _ => Err("DIRECTORY FAIL STEP"),
        }
    }

    fn cleanup(&mut self) -> Check {
        if !self.active { return Ok(()); }
        for i in 0..3 {
            if self.owned[i] && unsafe { ps5_sys::unlink(self.child(i).as_ptr().cast()) } == 0 {
                self.owned[i] = false;
            }
        }
        if self.owned.contains(&true) { return Err("CLEANUP FAIL UNLINK"); }
        if unsafe { ps5_sys::rmdir(self.path.as_ptr().cast()) } != 0 {
            return Err("CLEANUP FAIL RMDIR");
        }
        self.active = false;
        Ok(())
    }
}

impl Drop for Directory {
    fn drop(&mut self) {
        let _ = self.cleanup();
    }
}
