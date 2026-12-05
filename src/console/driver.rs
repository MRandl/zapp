use fdt::Fdt;

use crate::drivers::Mmio;

pub trait Console {
    const COMPATIBLE: &'static [&'static str];

    fn new(regs: Mmio) -> Self;

    fn write_byte(&mut self, byte: u8);
}

pub struct Driver {
    compatible: &'static [&'static str],
    write: fn(Mmio, &str),
}

impl Driver {
    const fn of<C: Console>() -> Self {
        Self {
            compatible: C::COMPATIBLE,
            write: write_with::<C>,
        }
    }

    pub fn matches(&self, fdt: &Fdt, path: &str) -> bool {
        self.compatible.iter().any(|c| fdt.is_compatible(path, c))
    }

    pub fn write(&self, regs: Mmio, s: &str) {
        (self.write)(regs, s)
    }
}

fn write_with<C: Console>(regs: Mmio, s: &str) {
    let mut console = C::new(regs);
    for byte in s.bytes() {
        console.write_byte(byte);
    }
}

pub static DRIVERS: &[Driver] = &[
    #[cfg(feature = "driver-pl011")]
    Driver::of::<crate::drivers::pl011::Pl011>(),
];
