use core::fmt::Write;

pub trait Board {
    type Console: Write;

    #[must_use]
    fn init(dtb: usize) -> bool;

    fn console() -> Self::Console;

    fn shutdown() -> !;
}

#[cfg(feature = "board-qemu-a72")]
mod qemu_a72;
#[cfg(feature = "board-rpi4")]
mod rpi4;

#[cfg(feature = "board-qemu-a72")]
pub use qemu_a72::QemuA72 as Current;
#[cfg(feature = "board-rpi4")]
pub use rpi4::Rpi4 as Current;
