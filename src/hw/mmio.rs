use core::{
    ptr::{read_volatile, write_volatile},
    sync::atomic::{AtomicUsize, Ordering},
};

#[derive(Clone, Copy)]
pub struct Mmio {
    base: usize,
    size: usize,
}

impl Mmio {
    pub const unsafe fn new(base: usize, size: usize) -> Self {
        Self { base, size }
    }

    pub fn read32(&self, off: usize) -> u32 {
        unsafe { read_volatile(self.addr::<u32>(off) as *const u32) }
    }

    pub fn write32(&self, off: usize, val: u32) {
        unsafe { write_volatile(self.addr::<u32>(off) as *mut u32, val) }
    }

    fn addr<T>(&self, off: usize) -> usize {
        let width = size_of::<T>();
        assert!(
            off.is_multiple_of(width) && off.checked_add(width).is_some_and(|end| end <= self.size),
            "mmio: {width}-byte access at {off:#x} outside {:#x}-byte region at {:#x}",
            self.size,
            self.base,
        );
        self.base + off
    }
}

pub struct MmioSlot {
    base: AtomicUsize,
    size: AtomicUsize,
}

impl MmioSlot {
    pub const fn empty() -> Self {
        Self {
            base: AtomicUsize::new(0),
            size: AtomicUsize::new(0),
        }
    }

    pub fn set(&self, mmio: Mmio) {
        self.size.store(mmio.size, Ordering::Relaxed);
        self.base.store(mmio.base, Ordering::Release);
    }

    pub fn get(&self) -> Option<Mmio> {
        match self.base.load(Ordering::Acquire) {
            0 => None,
            base => Some(Mmio {
                base,
                size: self.size.load(Ordering::Relaxed),
            }),
        }
    }
}
