use crate::arch::{halt_loop, psci};
use crate::board::{Board, BoardInitError, expect_machine, load_fdt};
use crate::console;

pub struct QemuVirt;

const MACHINE: &str = "linux,dummy-virt";

impl Board for QemuVirt {
    fn init(dtb: usize) -> Result<(), BoardInitError> {
        let fdt = load_fdt(dtb)?;

        console::init(&fdt, &[])?;
        expect_machine(&fdt, MACHINE)?;

        if !psci::probe(&fdt) {
            return Err(BoardInitError::MissingDevice("psci"));
        }

        Ok(())
    }

    fn shutdown() -> ! {
        psci::system_off();
        // shutdown failed / wait for hardware to shutdown -> park the core
        halt_loop()
    }
}
