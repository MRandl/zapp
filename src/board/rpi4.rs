use crate::arch::halt_loop;
use crate::board::{Board, BoardInitError, expect_machine, find_device, load_fdt};
use crate::console;
use crate::drivers::MmioSlot;
use crate::drivers::bcm2835_pm::{self, Bcm2835Pm};

pub struct Rpi4;

const MACHINE: &str = "brcm,bcm2711";

static PM: MmioSlot = MmioSlot::empty();

impl Board for Rpi4 {
    fn init(dtb: usize) -> Result<(), BoardInitError> {
        let fdt = load_fdt(dtb)?;

        console::init(&fdt, &["uart0"])?;
        expect_machine(&fdt, MACHINE)?;

        PM.set(find_device(
            &fdt,
            [fdt.alias("watchdog")],
            bcm2835_pm::COMPATIBLE,
        )?);

        Ok(())
    }

    fn shutdown() -> ! {
        if let Some(regs) = PM.get() {
            let mut pm = Bcm2835Pm::new(regs);
            pm.halt_on_reset();
            pm.watchdog_reset();
        }
        halt_loop()
    }
}
