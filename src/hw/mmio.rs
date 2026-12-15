use core::{
    marker::PhantomData,
    ptr::{read_volatile, write_volatile},
    sync::atomic::{AtomicUsize, Ordering},
};

use crate::hw::devicetree::MmioDevice;

#[derive(Clone, Copy)]
pub struct UntypedMmio {
    base: usize,
    size: usize,
}

impl UntypedMmio {
    pub unsafe fn new(base: usize, size: usize) -> Option<Self> {
        base.checked_add(size)?;
        Some(Self { base, size })
    }

    pub fn regs<D: MmioDevice>(self) -> Option<TypedMmio<D>> {
        (self.size >= D::MMIO_SIZE).then_some(TypedMmio {
            base: self.base,
            device: PhantomData,
        })
    }
}

pub struct TypedMmio<D> {
    base: usize,
    device: PhantomData<fn() -> D>,
}

impl<D> Clone for TypedMmio<D> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<D> Copy for TypedMmio<D> {}

impl<D: MmioDevice> TypedMmio<D> {
    pub fn erase(self) -> UntypedMmio {
        UntypedMmio {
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

    pub fn read32_at<const OFF: usize, const LEN: usize>(&self, index: usize) -> u32 {
        unsafe { read_volatile(self.address_at::<OFF, LEN, u32>(index) as *const u32) }
    }

    pub fn write32_at<const OFF: usize, const LEN: usize>(&self, index: usize, val: u32) {
        unsafe { write_volatile(self.address_at::<OFF, LEN, u32>(index) as *mut u32, val) }
    }

    fn address_at<const OFF: usize, const LEN: usize, T>(&self, index: usize) -> usize {
        const {
            assert!(
                OFF.is_multiple_of(size_of::<T>()) && OFF + LEN * size_of::<T>() <= D::MMIO_SIZE,
                "mmio: register array misaligned or outside the device's MMIO_SIZE",
            )
        };
        assert!(index < LEN, "mmio: register array index out of bounds");
        self.base + OFF + index * size_of::<T>()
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

    pub fn set(&self, mmio: UntypedMmio) {
        self.size.store(mmio.size, Ordering::Relaxed);
        self.base.store(mmio.base, Ordering::Release);
    }

    pub fn get(&self) -> Option<UntypedMmio> {
        match self.base.load(Ordering::Acquire) {
            0 => None,
            base => Some(UntypedMmio {
                base,
                size: self.size.load(Ordering::Relaxed),
            }),
        }
    }
}
