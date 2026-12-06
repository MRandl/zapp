use core::{
    fmt::{self, Write},
    iter, ptr,
    sync::atomic::{AtomicPtr, Ordering},
};

use fdt::Fdt;

use crate::hw::devicetree::{self, Compatible};
use crate::hw::mmio::{UntypedMmio, UntypedMmioSlot, TypedMmio};

pub trait Console: Compatible + Sized {
    fn new(regs: TypedMmio<Self>) -> Self;

    fn write_byte(&mut self, byte: u8);
}

pub struct Driver {
    probe: fn(&Fdt, &str) -> Option<UntypedMmio>,
    write: fn(UntypedMmio, &str),
}

impl Driver {
    pub const fn of<C: Console>() -> Self {
        Self {
            probe: probe_with::<C>,
            write: write_with::<C>,
        }
    }
}

fn probe_with<C: Console>(fdt: &Fdt, path: &str) -> Option<UntypedMmio> {
    devicetree::probe::<C>(fdt, path).map(TypedMmio::erase)
}

fn write_with<C: Console>(mmio: UntypedMmio, s: &str) {
    let Some(regs) = mmio.regs::<C>() else {
        return;
    };
    let mut console = C::new(regs);
    for byte in s.bytes() {
        console.write_byte(byte);
    }
}

static ACTIVE: AtomicPtr<Driver> = AtomicPtr::new(ptr::null_mut());
static REGS: UntypedMmioSlot = UntypedMmioSlot::empty();

pub fn init(fdt: &Fdt, drivers: &'static [Driver], fallback_aliases: &[&str]) -> bool {
    let candidates = iter::once(fdt.stdout_path())
        .chain(fallback_aliases.iter().map(|alias| fdt.alias(alias)))
        .flatten();

    for path in candidates {
        let Some((driver, regs)) = drivers
            .iter()
            .find_map(|d| (d.probe)(fdt, path).map(|regs| (d, regs)))
        else {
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
    regs: UntypedMmio,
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
