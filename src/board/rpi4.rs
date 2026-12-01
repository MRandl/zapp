use crate::arch::arm64::halt_loop;
use crate::board::Board;
use crate::drivers::bcm2835_pm::Bcm2835Pm;
use crate::drivers::pl011::Pl011;

pub struct Rpi4;

const PERIPH_BASE: usize = 0xFE00_0000;
const UART_BASE: usize = PERIPH_BASE + 0x0020_1000;
const PM_BASE: usize = PERIPH_BASE + 0x0010_0000;

impl Board for Rpi4 {
    type Console = Pl011;

    fn init(_dtb: usize) -> bool {
        true
    }

    fn console() -> Pl011 {
        unsafe { Pl011::new(UART_BASE) }
    }

    fn shutdown() -> ! {
        let mut pm = unsafe { Bcm2835Pm::new(PM_BASE) };
        pm.halt_on_reset();
        pm.watchdog_reset();
        halt_loop()
    }

    const KERNEL_LOAD_ADDR: usize = 0x0008_0000;
}
