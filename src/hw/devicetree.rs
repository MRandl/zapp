use fdt::Fdt;

use crate::hw::mmio::Mmio;

pub trait Compatible {
    const COMPATIBLE: &'static [&'static str];
    const MMIO_SIZE: usize;
}

pub fn load(dtb: usize) -> Option<Fdt<'static>> {
    unsafe { Fdt::from_addr(dtb) }
}

pub fn matches(fdt: &Fdt, path: &str, compatible: &[&str]) -> bool {
    compatible.iter().any(|c| fdt.is_compatible(path, c))
}

pub fn mmio(fdt: &Fdt, path: &str, min_size: usize) -> Option<Mmio> {
    fdt.reg(path, 0)
        .filter(|reg| reg.address != 0 && reg.size >= min_size)
        .and_then(|reg| unsafe { Mmio::new(reg.address, reg.size) })
}

#[allow(dead_code)]
pub fn find<'a, D: Compatible>(
    fdt: &Fdt<'a>,
    candidates: impl IntoIterator<Item = Option<&'a str>>,
) -> Option<Mmio> {
    candidates
        .into_iter()
        .flatten()
        .filter(|path| matches(fdt, path, D::COMPATIBLE))
        .find_map(|path| mmio(fdt, path, D::MMIO_SIZE))
}
