use fdt::Fdt;

use crate::hw::devicetree;

mod board_init_error;
pub use board_init_error::BoardInitError;

#[cfg(feature = "board-qemu-virt")]
mod qemu_virt;
#[cfg(feature = "board-rpi4")]
mod rpi4;

#[cfg(feature = "board-qemu-virt")]
pub use qemu_virt::QemuVirt as Current;
#[cfg(feature = "board-rpi4")]
pub use rpi4::Rpi4 as Current;

pub trait Board {
    fn init(dtb_ptr: usize) -> Result<(), BoardInitError>;
    fn shutdown() -> !;
}

fn load_fdt(dtb: usize) -> Result<Fdt<'static>, BoardInitError> {
    devicetree::load(dtb).ok_or(BoardInitError::NoDeviceTree(dtb))
}

fn expect_machine(fdt: &Fdt, machine: &'static str) -> Result<(), BoardInitError> {
    if fdt.is_compatible("/", machine) {
        Ok(())
    } else {
        Err(BoardInitError::WrongMachine(machine))
    }
}
