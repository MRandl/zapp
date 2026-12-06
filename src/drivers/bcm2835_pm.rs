use crate::hw::devicetree::MmioDevice;
use crate::hw::mmio::TypedMmio;

const RSTC: usize = 0x1c;
const RSTS: usize = 0x20;
const WDOG: usize = 0x24;

const PASSWORD: u32 = 0x5a00_0000;
const RSTS_HALT: u32 = 0x555;
const RSTC_WRCFG_MASK: u32 = 0x30;
const RSTC_WRCFG_FULL_RESET: u32 = 0x20;
const WDOG_TICKS: u32 = 10;

pub struct Bcm2835Pm {
    regs: TypedMmio<Self>,
}

impl MmioDevice for Bcm2835Pm {
    const COMPATIBLE: &'static [&'static str] = &["brcm,bcm2835-pm-wdt"];
    const MMIO_SIZE: usize = WDOG + 4;
}

impl Bcm2835Pm {
    pub const fn new(regs: TypedMmio<Self>) -> Self {
        Self { regs }
    }

    pub fn halt_on_reset(&mut self) {
        let rsts = self.regs.read32::<RSTS>();
        self.regs.write32::<RSTS>(rsts | PASSWORD | RSTS_HALT);
    }

    pub fn watchdog_reset(&mut self) {
        self.regs.write32::<WDOG>(PASSWORD | WDOG_TICKS);
        let rstc = self.regs.read32::<RSTC>() & !RSTC_WRCFG_MASK;
        self.regs
            .write32::<RSTC>(rstc | PASSWORD | RSTC_WRCFG_FULL_RESET);
    }
}
