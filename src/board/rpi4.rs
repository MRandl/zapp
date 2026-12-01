use core::sync::atomic::{AtomicUsize, Ordering};

use crate::arch::halt_loop;
use crate::board::{Board, InitError, expect_machine, find_device, load_fdt};
use crate::drivers::bcm2835_pm::{self, Bcm2835Pm};
use crate::drivers::pl011::{self, Pl011};

pub struct Rpi4;

const MACHINE: &str = "brcm,bcm2711";

static UART_BASE: AtomicUsize = AtomicUsize::new(0);
static PM_BASE: AtomicUsize = AtomicUsize::new(0);

impl Board for Rpi4 {
    type Console = Pl011;

    fn init(dtb: usize) -> Result<(), InitError> {
        let fdt = load_fdt(dtb)?;

        let uart = find_device(
            &fdt,
            [fdt.stdout_path(), fdt.alias("uart0")],
            pl011::COMPATIBLE,
        )?;
        UART_BASE.store(uart, Ordering::Relaxed);

        let pm = find_device(&fdt, [fdt.alias("watchdog")], bcm2835_pm::COMPATIBLE)?;
        PM_BASE.store(pm, Ordering::Relaxed);

        expect_machine(&fdt, MACHINE)
    }

    fn console() -> Pl011 {
        unsafe { Pl011::new(UART_BASE.load(Ordering::Relaxed)) }
    }

    fn shutdown() -> ! {
        let base = PM_BASE.load(Ordering::Relaxed);
        if base != 0 {
            let mut pm = unsafe { Bcm2835Pm::new(base) };
            pm.halt_on_reset();
            pm.watchdog_reset();
        }
        halt_loop()
    }
}
