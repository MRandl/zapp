use fdt::Fdt;

use crate::arch::halt_loop;
use crate::board::{Board, BoardInitError, expect_machine, load_fdt};
use crate::console;
use crate::drivers::bcm2835_pm::Bcm2835Pm;
use crate::drivers::pl011::Pl011;
use crate::hw::devicetree;
use crate::hw::mmio::{UntypedMmio, UntypedMmioSlot};

pub struct Rpi4;

const MACHINE: &str = "brcm,bcm2711";

static CONSOLES: &[console::Driver] = &[console::Driver::of::<Pl011>()];
static PM: UntypedMmioSlot = UntypedMmioSlot::empty();

impl Board for Rpi4 {
    fn init(dtb: usize) -> Result<Fdt<'static>, BoardInitError> {
        let fdt = load_fdt(dtb)?;

        if !console::init(&fdt, CONSOLES, &["uart0"]) {
            return Err(BoardInitError::MissingDevice("console"));
        }
        expect_machine(&fdt, MACHINE)?;

        let pm = devicetree::find::<Bcm2835Pm>(&fdt, [fdt.alias("watchdog")])
            .ok_or(BoardInitError::MissingDevice("watchdog"))?;
        PM.set(pm.erase());

        Ok(fdt)
    }

    fn shutdown() -> ! {
        if let Some(regs) = PM.get().and_then(UntypedMmio::regs) {
            let mut pm = Bcm2835Pm::new(regs);
            pm.halt_on_reset();
            pm.watchdog_reset();
        }
        halt_loop()
    }
}
