//! Private folders below the root the running profile can write to.
use core::ffi::{c_char, CStr};

extern "C" {
    fn suite_root() -> *const c_char;
}

const SIZE: usize = 64;

/// NUL-terminated path in fixed storage, independent of the heap under test.
#[derive(Clone, Copy)]
pub struct Path {
    buf: [u8; SIZE],
    len: usize,
}

impl Path {
    pub const EMPTY: Self = Self { buf: [0; SIZE], len: 0 };

    /// Append bytes, keeping room for the terminator.
    pub fn join(mut self, tail: &[u8]) -> Option<Self> {
        let end = self.len + tail.len();
        if end >= SIZE || tail.contains(&0) { return None; }
        self.buf[self.len..end].copy_from_slice(tail);
        self.len = end;
        Some(self)
    }

    /// Create a new private folder named `<prefix>-<six characters>`.
    pub fn temp_dir(prefix: &[u8]) -> Option<Self> {
        // The C side returns a static NUL-terminated string.
        let root = unsafe { CStr::from_ptr(suite_root()) };
        let mut path = Self::EMPTY.join(root.to_bytes())?.join(b"/")?.join(prefix)?.join(b"-XXXXXX")?;
        // The writable template ends in six Xs and a NUL.
        (!unsafe { ps5_sys::mkdtemp(path.buf.as_mut_ptr().cast()) }.is_null()).then_some(path)
    }

    pub fn as_cstr(&self) -> &CStr {
        // join() rejects NUL bytes and always leaves a zero after len.
        unsafe { CStr::from_bytes_with_nul_unchecked(&self.buf[..=self.len]) }
    }

    pub fn as_ptr(&self) -> *const c_char { self.buf.as_ptr().cast() }

    /// The six characters mkdtemp chose.
    pub fn id(&self) -> &str {
        self.len.checked_sub(6).and_then(|start| core::str::from_utf8(&self.buf[start..self.len]).ok())
            .unwrap_or("unknown")
    }
}
