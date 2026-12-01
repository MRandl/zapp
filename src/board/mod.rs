#[cfg(all(feature = "qemu-virt", feature = "rpi4"))]
compile_error!("select at most one board feature");

#[cfg(not(any(feature = "qemu-virt", feature = "rpi4")))]
compile_error!("select a board feature");

mod board;
#[cfg(feature = "qemu-virt")]
mod qemu_a72;
#[cfg(feature = "rpi4")]
mod rpi4;

pub use board::*;
#[cfg(feature = "qemu-virt")]
pub use qemu_a72::QemuA72 as Current;
#[cfg(feature = "rpi4")]
pub use rpi4::Rpi4 as Current;
