use crate::console::Console;
use crate::hw::devicetree::Compatible;
use crate::hw::mmio::TypedMmio;

const DR: usize = 0x00;
const FR: usize = 0x18;
const FR_TXFF: u32 = 1 << 5;

pub struct Pl011 {
    regs: TypedMmio<Self>,
}

impl Compatible for Pl011 {
    const COMPATIBLE: &'static [&'static str] = &["arm,pl011"];
    const MMIO_SIZE: usize = FR + 4;
}

impl Console for Pl011 {
    fn new(regs: TypedMmio<Self>) -> Self {
        Self { regs }
    }

    /// IMPORTANT: not thread safe.
    fn write_byte(&mut self, b: u8) {
        while self.regs.read32::<FR>() & FR_TXFF != 0 {}
        self.regs.write32::<DR>(b as u32);
    }
}
