use core::{
    fmt::{self, Write},
    iter, ptr,
    sync::atomic::{AtomicPtr, Ordering},
};

use fdt::Fdt;

use crate::hw::devicetree::{self, Compatible};
use crate::hw::mmio::{Mmio, MmioSlot};

pub trait Console: Compatible {
    fn new(regs: Mmio) -> Self;

    fn write_byte(&mut self, byte: u8);
}

pub struct Driver {
    compatible: &'static [&'static str],
    write: fn(Mmio, &str),
}

impl Driver {
    pub const fn of<C: Console>() -> Self {
        Self {
            compatible: C::COMPATIBLE,
            write: write_with::<C>,
        }
    }

    fn matches(&self, fdt: &Fdt, path: &str) -> bool {
        devicetree::matches(fdt, path, self.compatible)
    }
}

fn write_with<C: Console>(regs: Mmio, s: &str) {
    let mut console = C::new(regs);
    for byte in s.bytes() {
        console.write_byte(byte);
    }
}

static ACTIVE: AtomicPtr<Driver> = AtomicPtr::new(ptr::null_mut());
static REGS: MmioSlot = MmioSlot::empty();

pub fn init(fdt: &Fdt, drivers: &'static [Driver], fallback_aliases: &[&str]) -> bool {
    let candidates = iter::once(fdt.stdout_path())
        .chain(fallback_aliases.iter().map(|alias| fdt.alias(alias)))
        .flatten();

    for path in candidates {
        let Some(driver) = drivers.iter().find(|d| d.matches(fdt, path)) else {
            continue;
        };
        let Some(regs) = devicetree::mmio(fdt, path) else {
            continue;
        };
        REGS.set(regs);
        ACTIVE.store(ptr::from_ref(driver).cast_mut(), Ordering::Release);
        return true;
    }

    false
}

struct Active {
    driver: &'static Driver,
    regs: Mmio,
}

impl Write for Active {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        (self.driver.write)(self.regs, s);
        Ok(())
    }
}

fn active() -> Option<Active> {
    let driver = unsafe { ACTIVE.load(Ordering::Acquire).as_ref() }?;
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
