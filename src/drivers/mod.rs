use core::{
    ptr::{read_volatile, write_volatile},
    sync::atomic::{AtomicUsize, Ordering},
};

use fdt::Fdt;

#[cfg(feature = "driver-bcm2835-pm")]
pub mod bcm2835_pm;
#[cfg(feature = "driver-pl011")]
pub mod pl011;

#[derive(Clone, Copy)]
pub struct Mmio {
    base: usize,
}

impl Mmio {
    pub const unsafe fn new(base: usize) -> Self {
        Self { base }
    }

    pub fn from_fdt(fdt: &Fdt, path: &str) -> Option<Self> {
        fdt.reg_address(path, 0)
            .filter(|&addr| addr != 0)
            .map(|addr| unsafe { Self::new(addr) })
    }

    pub fn read32(&self, off: usize) -> u32 {
        unsafe { read_volatile((self.base + off) as *const u32) }
    }

    pub fn write32(&self, off: usize, val: u32) {
        unsafe { write_volatile((self.base + off) as *mut u32, val) }
    }
}

pub struct MmioSlot(AtomicUsize);

impl MmioSlot {
    pub const fn empty() -> Self {
        Self(AtomicUsize::new(0))
    }

    pub fn set(&self, mmio: Mmio) {
        self.0.store(mmio.base, Ordering::Relaxed);
    }

    pub fn get(&self) -> Option<Mmio> {
        match self.0.load(Ordering::Relaxed) {
            0 => None,
            base => Some(Mmio { base }),
        }
    }
}
