use crate::arch::{arm64::psci, halt_loop};
use crate::board::{
    Board, BoardInitError, Platform, expect_machine, install_irq, load_fdt, model, timer_irq,
};
use crate::console;
use crate::drivers::gic400::Gic400;
use crate::drivers::pl011::Pl011;
use crate::sync::Once;

pub struct QemuVirt;

const MACHINE: &str = "linux,dummy-virt";

static CONSOLES: &[console::Driver] = &[console::Driver::for_device::<Pl011>()];
static GIC: Once<Gic400> = Once::new();

impl Board for QemuVirt {
    fn init(dtb: usize) -> Result<Platform, BoardInitError> {
        let fdt = load_fdt(dtb)?;

        if !console::init(&fdt, CONSOLES, &[]) {
            return Err(BoardInitError::MissingDevice("console"));
        }
        expect_machine(&fdt, MACHINE)?;

        if !psci::probe(&fdt) {
            return Err(BoardInitError::MissingDevice("psci"));
        }

        let gic = install_irq(&GIC, Gic400::probe(&fdt))?;
        gic.init();

        Ok(Platform {
            model: model(&fdt),
            timer_irq: timer_irq(&fdt, gic)?,
        })
    }

    fn shutdown() -> ! {
        psci::system_off();
        // shutdown failed / wait for hardware to shutdown -> park the core
        halt_loop()
    }
}
