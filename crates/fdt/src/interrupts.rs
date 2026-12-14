use crate::blob::Fdt;
use crate::bytes::big_endian_32;
use crate::path::parent;

pub const MAX_INTERRUPT_CELLS: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InterruptSpec {
    pub controller: u32,
    cells: [u32; MAX_INTERRUPT_CELLS],
    len: usize,
}

impl InterruptSpec {
    pub fn cells(&self) -> &[u32] {
        &self.cells[..self.len]
    }
}

impl Fdt<'_> {
    pub fn interrupt_parent(&self, path: &str) -> Option<u32> {
        let mut path = path;
        loop {
            if let Some(phandle) = self.find_node(path)?.property_u32("interrupt-parent") {
                return Some(phandle);
            }
            if path.trim_end_matches('/').is_empty() {
                return None;
            }
            path = parent(path);
        }
    }

    pub fn interrupt(&self, path: &str, index: usize) -> Option<InterruptSpec> {
        let interrupts = self.find_node(path)?.property("interrupts")?;
        let controller = self.interrupt_parent(path)?;
        let controller_path = self.path_of_phandle(controller)?;
        let len = self
            .find_node(&controller_path)?
            .property_u32("#interrupt-cells")? as usize;
        if !(1..=MAX_INTERRUPT_CELLS).contains(&len) {
            return None;
        }
        let start = index.checked_mul(len * 4)?;
        let entry = interrupts.get(start..start.checked_add(len * 4)?)?;
        let mut cells = [0; MAX_INTERRUPT_CELLS];
        for (i, cell) in cells.iter_mut().take(len).enumerate() {
            *cell = big_endian_32(entry, i * 4)?;
        }
        Some(InterruptSpec {
            controller,
            cells,
            len,
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::fixtures::{qemu_virt, rpi4, zero2w};

    #[test]
    fn interrupt_parent_is_inherited() {
        assert_eq!(rpi4().interrupt_parent("/timer"), Some(1));
        assert_eq!(zero2w().interrupt_parent("/timer"), Some(0x18));
        assert_eq!(zero2w().interrupt_parent("/soc/serial@7e201000"), Some(1));
    }

    #[test]
    fn gic_interrupts() {
        let spec = rpi4().interrupt("/timer", 1).expect("rpi4 timer");
        assert_eq!(spec.controller, 1);
        assert_eq!(spec.cells(), &[1, 14, 0xf08]);

        let fdt = qemu_virt();
        let gic = fdt
            .find_node("/intc@8000000")
            .and_then(|n| n.phandle())
            .expect("gic phandle");
        let spec = fdt.interrupt("/timer", 1).expect("virt timer");
        assert_eq!(spec.controller, gic);
        assert_eq!(spec.cells(), &[1, 14, 0x104]);
        assert_eq!(
            fdt.interrupt("/pl011@9000000", 0)
                .map(|s| s.cells().to_vec()),
            Some(vec![0, 1, 4])
        );
        assert!(fdt.interrupt("/timer", 4).is_none());
        assert!(fdt.interrupt("/psci", 0).is_none());
    }

    #[test]
    fn bcm2836_interrupts() {
        let fdt = zero2w();
        let spec = fdt.interrupt("/timer", 1).expect("zero 2 w timer");
        assert_eq!(spec.controller, 0x18);
        assert_eq!(spec.cells(), &[1, 4]);
        let spec = fdt
            .interrupt("/soc/interrupt-controller@7e00b200", 0)
            .expect("armctrl parent");
        assert_eq!(spec.controller, 0x18);
        assert_eq!(spec.cells(), &[8, 4]);
        assert_eq!(
            fdt.reg_address("/soc/interrupt-controller@40000000", 0),
            Some(0x4000_0000)
        );
        assert_eq!(
            fdt.reg_address("/soc/interrupt-controller@7e00b200", 0),
            Some(0x3f00_b200)
        );
    }
}
