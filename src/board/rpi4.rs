use core::ptr::{read_volatile, write_volatile};

use crate::board::Board;

pub struct Rpi4;

const PERIPH_BASE: usize = 0xFE00_0000;
const PM_BASE: usize = PERIPH_BASE + 0x0010_0000;
const PM_RSTC: *mut u32 = (PM_BASE + 0x1c) as *mut u32;
const PM_RSTS: *mut u32 = (PM_BASE + 0x20) as *mut u32;
const PM_WDOG: *mut u32 = (PM_BASE + 0x24) as *mut u32;

const PM_PASSWORD: u32 = 0x5a00_0000;
const PM_RSTS_HALT: u32 = 0x555;
const PM_RSTC_WRCFG_MASK: u32 = 0x30;
const PM_RSTC_WRCFG_FULL_RESET: u32 = 0x20;
const PM_WDOG_TICKS: u32 = 10;

impl Board for Rpi4 {
    fn init(_dtb : usize) -> bool {
        true
    }

    fn shutdown() -> ! {
        unsafe {
            core::arch::asm!("msr daifset, #0xf", options(nomem, nostack));

            let rsts = read_volatile(PM_RSTS);

            // write to reset state, that we should HALT on the next reset,
            // preventing kernel boot
            write_volatile(PM_RSTS, rsts | PM_PASSWORD | PM_RSTS_HALT);

            // start a watchdog for shutdown with the given ticks
            write_volatile(PM_WDOG, PM_PASSWORD | PM_WDOG_TICKS);

            // watchdog on end of ticks should reset the system
            let rstc = read_volatile(PM_RSTC) & !PM_RSTC_WRCFG_MASK;
            write_volatile(PM_RSTC, rstc | PM_PASSWORD | PM_RSTC_WRCFG_FULL_RESET);
        }

        loop {
            unsafe { core::arch::asm!("wfe", options(nomem, nostack)) };
        }
    }

    const KERNEL_LOAD_ADDR: usize = 0x0008_0000;
    const UART_BASE: usize = PERIPH_BASE + 0x0020_1000;
}
