use core::sync::atomic::{AtomicUsize, Ordering};

use crate::arch::{halt_loop, psci};
use crate::board::{Board, InitError, expect_machine, find_device, load_fdt};
use crate::drivers::pl011::{self, Pl011};

pub struct QemuVirt;

const MACHINE: &str = "linux,dummy-virt";

static UART_BASE: AtomicUsize = AtomicUsize::new(0);

impl Board for QemuVirt {
    type Console = Pl011;

    fn init(dtb: usize) -> Result<(), InitError> {
        let fdt = load_fdt(dtb)?;

        let uart = find_device(&fdt, [fdt.stdout_path()], pl011::COMPATIBLE)?;
        UART_BASE.store(uart, Ordering::Relaxed);

        if !psci::probe(&fdt) {
            return Err(InitError::MissingDevice("psci"));
        }

        expect_machine(&fdt, MACHINE)
    }

    fn console() -> Pl011 {
        unsafe { Pl011::new(UART_BASE.load(Ordering::Relaxed)) }
    }

    fn shutdown() -> ! {
        psci::system_off();
        // shutdown failed / wait for hardware to shutdown -> park the core
        halt_loop()
    }
}
