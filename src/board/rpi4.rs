use core::sync::atomic::{AtomicUsize, Ordering};

use crate::arch::halt_loop;
use crate::board::Board;
use crate::drivers::bcm2835_pm::{self, Bcm2835Pm};
use crate::drivers::pl011::{self, Pl011};
use crate::fdt::Fdt;

pub struct Rpi4;

static UART_BASE: AtomicUsize = AtomicUsize::new(0);
static PM_BASE: AtomicUsize = AtomicUsize::new(0);

impl Board for Rpi4 {
    type Console = Pl011;

    fn init(dtb: usize) -> bool {
        let Some(fdt) = (unsafe { Fdt::from_addr(dtb) }) else {
            return false;
        };
        let Some(uart) = [fdt.stdout_path(), fdt.alias("uart0")]
            .into_iter()
            .flatten()
            .find(|path| fdt.is_compatible(path, pl011::COMPATIBLE))
            .and_then(|path| fdt.reg_address(path, 0))
        else {
            return false;
        };
        UART_BASE.store(uart, Ordering::Relaxed);

        let Some(pm) = fdt
            .alias("watchdog")
            .filter(|path| fdt.is_compatible(path, bcm2835_pm::COMPATIBLE))
            .and_then(|path| fdt.reg_address(path, 0))
        else {
            return false;
        };
        PM_BASE.store(pm, Ordering::Relaxed);

        fdt.is_compatible("/", "brcm,bcm2711")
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

    const KERNEL_LOAD_ADDR: usize = 0x0008_0000;
}
