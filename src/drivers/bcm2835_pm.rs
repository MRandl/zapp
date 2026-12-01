use core::ptr::{read_volatile, write_volatile};

const RSTC: usize = 0x1c;
const RSTS: usize = 0x20;
const WDOG: usize = 0x24;

const PASSWORD: u32 = 0x5a00_0000;
const RSTS_HALT: u32 = 0x555;
const RSTC_WRCFG_MASK: u32 = 0x30;
const RSTC_WRCFG_FULL_RESET: u32 = 0x20;
const WDOG_TICKS: u32 = 10;

pub const COMPATIBLE: &str = "brcm,bcm2835-pm-wdt";

pub struct Bcm2835Pm {
    base: usize,
}

impl Bcm2835Pm {
    pub const unsafe fn new(base: usize) -> Self {
        Self { base }
    }

    fn read(&self, off: usize) -> u32 {
        unsafe { read_volatile((self.base + off) as *const u32) }
    }

    fn write(&mut self, off: usize, val: u32) {
        unsafe { write_volatile((self.base + off) as *mut u32, val) }
    }

    pub fn halt_on_reset(&mut self) {
        let rsts = self.read(RSTS);
        self.write(RSTS, rsts | PASSWORD | RSTS_HALT);
    }

    pub fn watchdog_reset(&mut self) {
        self.write(WDOG, PASSWORD | WDOG_TICKS);
        let rstc = self.read(RSTC) & !RSTC_WRCFG_MASK;
        self.write(RSTC, rstc | PASSWORD | RSTC_WRCFG_FULL_RESET);
    }
}
