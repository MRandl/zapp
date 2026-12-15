use fdt::Fdt;

use crate::arch::arm64;
use crate::hw::devicetree::InterruptParent;
use crate::irq::{self, Controller, Line};
use crate::sync::Once;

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

pub struct Platform {
    pub model: &'static str,
    pub timer_irq: Line,
}

pub trait Board {
    fn init(dtb_ptr: usize) -> Result<Platform, BoardInitError>;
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

fn model(fdt: &Fdt<'static>) -> &'static str {
    fdt.property_str("/", "model").unwrap_or("an unknown board")
}

fn install_irq<C: Controller + InterruptParent>(
    slot: &'static Once<C>,
    controller: Option<C>,
) -> Result<&'static C, BoardInitError> {
    let controller = controller.ok_or(BoardInitError::MissingDevice("interrupt controller"))?;
    let controller = slot
        .set(controller)
        .map_err(|_| BoardInitError::Irq(irq::IrqError::AlreadyInstalled))?;
    irq::install(controller).map_err(BoardInitError::Irq)?;
    Ok(controller)
}

fn timer_irq(fdt: &Fdt, parent: &impl InterruptParent) -> Result<Line, BoardInitError> {
    arm64::timer::fdt_interrupt(fdt)
        .and_then(|spec| parent.translate(&spec))
        .ok_or(BoardInitError::MissingDevice("timer interrupt"))
}
