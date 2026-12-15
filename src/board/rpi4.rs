use crate::arch::halt_loop;
use crate::board::{
    Board, BoardInitError, Platform, expect_machine, install_irq, load_fdt, model, timer_irq,
};
use crate::console;
use crate::drivers::bcm2835_pm::Bcm2835Pm;
use crate::drivers::gic400::Gic400;
use crate::drivers::pl011::Pl011;
use crate::hw::devicetree;
use crate::hw::mmio::{UntypedMmio, UntypedMmioSlot};
use crate::sync::Once;

pub struct Rpi4;

const MACHINE: &str = "brcm,bcm2711";

static CONSOLES: &[console::Driver] = &[console::Driver::of::<Pl011>()];
static PM: UntypedMmioSlot = UntypedMmioSlot::empty();
static GIC: Once<Gic400> = Once::new();

impl Board for Rpi4 {
    fn init(dtb: usize) -> Result<Platform, BoardInitError> {
        let fdt = load_fdt(dtb)?;

        if !console::init(&fdt, CONSOLES, &["uart0"]) {
            return Err(BoardInitError::MissingDevice("console"));
        }
        expect_machine(&fdt, MACHINE)?;

        let pm = devicetree::find::<Bcm2835Pm>(&fdt, [fdt.alias("watchdog")])
            .ok_or(BoardInitError::MissingDevice("watchdog"))?;
        PM.set(pm.erase());

        let gic = install_irq(&GIC, Gic400::probe(&fdt))?;
        gic.init();

        Ok(Platform {
            model: model(&fdt),
            timer_irq: timer_irq(&fdt, gic)?,
        })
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
