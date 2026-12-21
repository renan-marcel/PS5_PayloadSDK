//! Shared by the standalone application and the console test suite.
use core::fmt::{self, Write};

#[derive(Debug, PartialEq, Eq)]
pub enum Error { InvalidName, Overflow, Capacity, Delivery }

struct Text<'a> {
    bytes: &'a mut [u8],
    used: usize,
}

impl Write for Text<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let end = self.used.checked_add(s.len()).ok_or(fmt::Error)?;
        self.bytes.get_mut(self.used..end).ok_or(fmt::Error)?.copy_from_slice(s.as_bytes());
        self.used = end;
        Ok(())
    }
}

/// Sum the samples with overflow checking and deliver one complete message.
pub fn run(
    name: &str,
    samples: &[u32],
    buffer: &mut [u8],
    deliver: impl FnOnce(&str) -> bool,
) -> Result<(), Error> {
    if name.trim().is_empty() || name.chars().any(char::is_control) {
        return Err(Error::InvalidName);
    }
    let sum = samples.iter().try_fold(0u32, |a, &b| a.checked_add(b)).ok_or(Error::Overflow)?;
    let mut text = Text { bytes: buffer, used: 0 };
    write!(text, "{name} | N {} | SUM {sum}", samples.len()).map_err(|_| Error::Capacity)?;
    let message = core::str::from_utf8(&text.bytes[..text.used]).map_err(|_| Error::Capacity)?;
    deliver(message).then_some(()).ok_or(Error::Delivery)
}
