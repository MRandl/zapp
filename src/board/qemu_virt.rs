use crate::arch::{halt_loop, psci};
use crate::board::{Board, InitError, expect_machine, load_fdt};
use crate::console;

pub struct QemuVirt;

const MACHINE: &str = "linux,dummy-virt";

impl Board for QemuVirt {
    fn init(dtb: usize) -> Result<(), InitError> {
        let fdt = load_fdt(dtb)?;

        console::init(&fdt, &[])?;
        expect_machine(&fdt, MACHINE)?;

        if !psci::probe(&fdt) {
            return Err(InitError::MissingDevice("psci"));
        }

        Ok(())
    }

    fn shutdown() -> ! {
        psci::system_off();
        // shutdown failed / wait for hardware to shutdown -> park the core
        halt_loop()
    }
}
