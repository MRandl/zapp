use fdt::Fdt;

use crate::arch::{halt_loop, psci};
use crate::board::{Board, BoardInitError, expect_machine, load_fdt};
use crate::console;
use crate::drivers::pl011::Pl011;

pub struct QemuVirt;

const MACHINE: &str = "linux,dummy-virt";

static CONSOLES: &[console::Driver] = &[console::Driver::of::<Pl011>()];

impl Board for QemuVirt {
    fn init(dtb: usize) -> Result<Fdt<'static>, BoardInitError> {
        let fdt = load_fdt(dtb)?;

        if !console::init(&fdt, CONSOLES, &[]) {
            return Err(BoardInitError::MissingDevice("console"));
        }
        expect_machine(&fdt, MACHINE)?;

        if !psci::probe(&fdt) {
            return Err(BoardInitError::MissingDevice("psci"));
        }

        Ok(fdt)
    }

    fn shutdown() -> ! {
        psci::system_off();
        // shutdown failed / wait for hardware to shutdown -> park the core
        halt_loop()
    }
}
