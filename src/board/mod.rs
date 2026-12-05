use fdt::Fdt;

use crate::drivers::Mmio;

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
    unsafe { Fdt::from_addr(dtb) }.ok_or(BoardInitError::NoDeviceTree(dtb))
}

fn expect_machine(fdt: &Fdt, machine: &'static str) -> Result<(), BoardInitError> {
    if fdt.is_compatible("/", machine) {
        Ok(())
    } else {
        Err(BoardInitError::WrongMachine(machine))
    }
}

#[allow(dead_code)]
fn find_device<'a>(
    fdt: &Fdt<'a>,
    candidates: impl IntoIterator<Item = Option<&'a str>>,
    compatible: &'static str,
) -> Result<Mmio, BoardInitError> {
    candidates
        .into_iter()
        .flatten()
        .find(|path| fdt.is_compatible(path, compatible))
        .and_then(|path| Mmio::from_fdt(fdt, path))
        .ok_or(BoardInitError::MissingDevice(compatible))
}
