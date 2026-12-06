use fdt::Fdt;

use crate::hw::mmio::Mmio;

pub trait Compatible {
    const COMPATIBLE: &'static [&'static str];
}

pub fn load(dtb: usize) -> Option<Fdt<'static>> {
    unsafe { Fdt::from_addr(dtb) }
}

pub fn matches(fdt: &Fdt, path: &str, compatible: &[&str]) -> bool {
    compatible.iter().any(|c| fdt.is_compatible(path, c))
}

pub fn mmio(fdt: &Fdt, path: &str) -> Option<Mmio> {
    fdt.reg_address(path, 0)
        .filter(|&addr| addr != 0)
        .map(|addr| unsafe { Mmio::new(addr) })
}
