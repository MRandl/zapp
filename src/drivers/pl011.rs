use core::{fmt::Write, ptr};

const DR: usize = 0x00;
const FR: usize = 0x18;
const FR_TXFF: u32 = 1 << 5;

pub const COMPATIBLE: &str = "arm,pl011";

pub struct Pl011 {
    base: usize,
}

impl Pl011 {
    pub const unsafe fn new(base: usize) -> Self {
        Self { base }
    }

    /// IMPORTANT: not thread safe.
    fn write_byte(&mut self, b: u8) {
        unsafe {
            while ptr::read_volatile((self.base + FR) as *const u32) & FR_TXFF != 0 {}
            ptr::write_volatile((self.base + DR) as *mut u32, b as u32);
        }
    }
}

impl Write for Pl011 {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        if self.base == 0 {
            return Err(core::fmt::Error);
        }
        for b in s.bytes() {
            self.write_byte(b);
        }
        Ok(())
    }
}
