use fdt::{Fdt, InterruptSpec, NodePath};

use crate::hw::mmio::{TypedMmio, UntypedMmio};
use crate::irq::Line;

pub trait MmioDevice {
    const COMPATIBLE: &'static [&'static str];
    const MMIO_SIZE: usize;
}

pub trait InterruptParent {
    fn translate(&self, spec: &InterruptSpec) -> Option<Line>;
}

pub fn probe<D: MmioDevice>(fdt: &Fdt, path: &str) -> Option<TypedMmio<D>> {
    probe_reg(fdt, path, 0)
}

pub fn probe_reg<D: MmioDevice>(fdt: &Fdt, path: &str, index: usize) -> Option<TypedMmio<D>> {
    if !D::COMPATIBLE.iter().any(|c| fdt.is_compatible(path, c)) {
        return None;
    }
    let reg = fdt.reg(path, index).filter(|reg| reg.address != 0)?;
    unsafe { UntypedMmio::new(reg.address, reg.size) }?.identify()
}

pub fn find_compatible<D: MmioDevice>(fdt: &Fdt) -> Option<NodePath> {
    D::COMPATIBLE.iter().find_map(|c| fdt.find_compatible(c))
}

#[allow(dead_code)]
pub fn find<'a, D: MmioDevice>(
    fdt: &Fdt<'a>,
    candidates: impl IntoIterator<Item = Option<&'a str>>,
) -> Option<TypedMmio<D>> {
    candidates
        .into_iter()
        .flatten()
        .find_map(|path| probe(fdt, path))
}
