mod driver;

use core::{
    fmt::{self, Write},
    iter,
    sync::atomic::{AtomicUsize, Ordering},
};

use fdt::Fdt;

use crate::board::BoardInitError;
use crate::drivers::{Mmio, MmioSlot};

pub use driver::Console;
use driver::{DRIVERS, Driver};

static ACTIVE: AtomicUsize = AtomicUsize::new(usize::MAX);
static REGS: MmioSlot = MmioSlot::empty();

pub fn init(fdt: &Fdt, fallback_aliases: &[&str]) -> Result<(), BoardInitError> {
    let candidates = iter::once(fdt.stdout_path())
        .chain(fallback_aliases.iter().map(|alias| fdt.alias(alias)))
        .flatten();

    for path in candidates {
        let Some(index) = DRIVERS.iter().position(|d| d.matches(fdt, path)) else {
            continue;
        };
        let Some(regs) = Mmio::from_fdt(fdt, path) else {
            continue;
        };
        REGS.set(regs);
        ACTIVE.store(index, Ordering::Release);
        return Ok(());
    }

    Err(BoardInitError::MissingDevice("console"))
}

struct Active {
    driver: &'static Driver,
    regs: Mmio,
}

impl Write for Active {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.driver.write(self.regs, s);
        Ok(())
    }
}

fn active() -> Option<Active> {
    let driver = DRIVERS.get(ACTIVE.load(Ordering::Acquire))?;
    let regs = REGS.get()?;
    Some(Active { driver, regs })
}

pub fn print(args: fmt::Arguments) {
    if let Some(mut console) = active() {
        let _ = console.write_fmt(args);
    }
}

macro_rules! kprintln {
    () => {
        $crate::console::print(format_args!("\n"))
    };
    ($($arg:tt)*) => {
        $crate::console::print(format_args!("{}\n", format_args!($($arg)*)))
    };
}
