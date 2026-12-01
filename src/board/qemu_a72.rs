use crate::arch::arm64::{halt_loop, psci};
use crate::board::Board;
use crate::fdt::Fdt;

pub struct QemuA72;

const RAM_BASE: usize = 0x4000_0000;

impl Board for QemuA72 {
    fn init(dtb: usize) -> bool {
        let addr = if dtb != 0 { dtb } else { RAM_BASE };
        unsafe { Fdt::from_addr(addr) }.is_some_and(|fdt| psci::probe(&fdt))
    }

    fn shutdown() -> ! {
        psci::system_off();
        // shutdown failed / wait for hardware to shutdown -> park the core
        halt_loop()
    }

    const KERNEL_LOAD_ADDR: usize = 0x4020_0000;
    const UART_BASE: usize = 0x0900_0000;
}
