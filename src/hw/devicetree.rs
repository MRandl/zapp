use fdt::Fdt;

use crate::hw::mmio::{UntypedMMIO, TypedMMIO};

pub trait Compatible {
    const COMPATIBLE: &'static [&'static str];
    const MMIO_SIZE: usize;
}

pub fn load(dtb: usize) -> Option<Fdt<'static>> {
    unsafe { Fdt::from_addr(dtb) }
}

pub fn probe<D: Compatible>(fdt: &Fdt, path: &str) -> Option<TypedMMIO<D>> {
    if !D::COMPATIBLE.iter().any(|c| fdt.is_compatible(path, c)) {
        return None;
    }
    let reg = fdt.reg(path, 0).filter(|reg| reg.address != 0)?;
    unsafe { UntypedMMIO::new(reg.address, reg.size) }?.regs()
}

#[allow(dead_code)]
pub fn find<'a, D: Compatible>(
    fdt: &Fdt<'a>,
    candidates: impl IntoIterator<Item = Option<&'a str>>,
) -> Option<TypedMMIO<D>> {
    candidates
        .into_iter()
        .flatten()
        .find_map(|path| probe(fdt, path))
}
