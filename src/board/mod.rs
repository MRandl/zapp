mod board;
#[cfg(feature = "qemu-virt")]
mod qemu_virt;
#[cfg(feature = "rpi4")]
mod rpi4;

pub use board::*;
#[cfg(feature = "qemu-virt")]
pub use qemu_virt::QemuVirt as Current;
#[cfg(feature = "rpi4")]
pub use rpi4::Rpi4 as Current;
