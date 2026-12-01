use core::fmt::{self, Display, Write};

use fdt::Fdt;

pub trait Board {
    type Console: Write;

    fn init(dtb: usize) -> Result<(), InitError>;

    fn console() -> Self::Console;

    fn shutdown() -> !;
}

#[derive(Debug)]
pub enum InitError {
    NoDeviceTree(usize),
    MissingDevice(&'static str),
    WrongMachine(&'static str),
}

impl Display for InitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDeviceTree(addr) => write!(f, "no valid device tree at {addr:#x}"),
            Self::MissingDevice(what) => write!(f, "no usable {what} in the device tree"),
            Self::WrongMachine(machine) => write!(f, "device tree is not for a {machine} machine"),
        }
    }
}

fn load_fdt(dtb: usize) -> Result<Fdt<'static>, InitError> {
    unsafe { Fdt::from_addr(dtb) }.ok_or(InitError::NoDeviceTree(dtb))
}

fn expect_machine(fdt: &Fdt, machine: &'static str) -> Result<(), InitError> {
    if fdt.is_compatible("/", machine) {
        Ok(())
    } else {
        Err(InitError::WrongMachine(machine))
    }
}

fn find_device<'a>(
    fdt: &Fdt<'a>,
    candidates: impl IntoIterator<Item = Option<&'a str>>,
    compatible: &'static str,
) -> Result<usize, InitError> {
    candidates
        .into_iter()
        .flatten()
        .find(|path| fdt.is_compatible(path, compatible))
        .and_then(|path| fdt.reg_address(path, 0))
        .ok_or(InitError::MissingDevice(compatible))
}

#[cfg(feature = "board-qemu-virt")]
mod qemu_virt;
#[cfg(feature = "board-rpi4")]
mod rpi4;

#[cfg(feature = "board-qemu-virt")]
pub use qemu_virt::QemuVirt as Current;
#[cfg(feature = "board-rpi4")]
pub use rpi4::Rpi4 as Current;
