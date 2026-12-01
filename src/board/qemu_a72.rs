use core::sync::atomic::{AtomicUsize, Ordering};

use crate::arch::{halt_loop, psci};
use crate::board::Board;
use crate::drivers::pl011::{self, Pl011};
use crate::fdt::Fdt;

pub struct QemuA72;

const RAM_BASE: usize = 0x4000_0000;

static UART_BASE: AtomicUsize = AtomicUsize::new(0);

impl Board for QemuA72 {
    type Console = Pl011;

    fn init(dtb: usize) -> bool {
        let addr = if dtb != 0 { dtb } else { RAM_BASE };
        let Some(fdt) = (unsafe { Fdt::from_addr(addr) }) else {
            return false;
        };
        let Some(uart) = fdt
            .stdout_path()
            .filter(|path| fdt.is_compatible(path, pl011::COMPATIBLE))
            .and_then(|path| fdt.reg_address(path, 0))
        else {
            return false;
        };
        UART_BASE.store(uart, Ordering::Relaxed);
        psci::probe(&fdt)
    }

    fn console() -> Pl011 {
        unsafe { Pl011::new(UART_BASE.load(Ordering::Relaxed)) }
    }

    fn shutdown() -> ! {
        psci::system_off();
        // shutdown failed / wait for hardware to shutdown -> park the core
        halt_loop()
    }

    const KERNEL_LOAD_ADDR: usize = 0x4020_0000;
}
