use core::{
    marker::PhantomData,
    ptr::{read_volatile, write_volatile},
    sync::atomic::{AtomicUsize, Ordering},
};

use crate::hw::devicetree::Compatible;

#[derive(Clone, Copy)]
pub struct UntypedMMIO {
    base: usize,
    size: usize,
}

impl UntypedMMIO {
    pub unsafe fn new(base: usize, size: usize) -> Option<Self> {
        base.checked_add(size)?;
        Some(Self { base, size })
    }

    pub fn regs<D: Compatible>(self) -> Option<TypedMMIO<D>> {
        (self.size >= D::MMIO_SIZE).then_some(TypedMMIO {
            base: self.base,
            device: PhantomData,
        })
    }
}

pub struct TypedMMIO<D> {
    base: usize,
    device: PhantomData<fn() -> D>,
}

impl<D> Clone for TypedMMIO<D> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<D> Copy for TypedMMIO<D> {}

impl<D: Compatible> TypedMMIO<D> {
    pub fn erase(self) -> UntypedMMIO {
        UntypedMMIO {
            base: self.base,
            size: D::MMIO_SIZE,
        }
    }

    pub fn read32<const OFF: usize>(&self) -> u32 {
        unsafe { read_volatile(self.address::<OFF, u32>() as *const u32) }
    }

    pub fn write32<const OFF: usize>(&self, val: u32) {
        unsafe { write_volatile(self.address::<OFF, u32>() as *mut u32, val) }
    }

    fn address<const OFF: usize, T>(&self) -> usize {
        const {
            assert!(
                OFF.is_multiple_of(size_of::<T>()) && OFF + size_of::<T>() <= D::MMIO_SIZE,
                "mmio: register access misaligned or outside the device's MMIO_SIZE",
            )
        };
        self.base + OFF
    }
}

pub struct UntypedMmioSlot {
    base: AtomicUsize,
    size: AtomicUsize,
}

impl UntypedMmioSlot {
    pub const fn empty() -> Self {
        Self {
            base: AtomicUsize::new(0),
            size: AtomicUsize::new(0),
        }
    }

    pub fn set(&self, mmio: UntypedMMIO) {
        self.size.store(mmio.size, Ordering::Relaxed);
        self.base.store(mmio.base, Ordering::Release);
    }

    pub fn get(&self) -> Option<UntypedMMIO> {
        match self.base.load(Ordering::Acquire) {
            0 => None,
            base => Some(UntypedMMIO {
                base,
                size: self.size.load(Ordering::Relaxed),
            }),
        }
    }
}
