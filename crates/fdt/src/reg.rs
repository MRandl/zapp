use crate::blob::Fdt;
use crate::bytes::read_cells;
use crate::path::parent;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reg {
    pub address: usize,
    pub size: usize,
}

impl Fdt<'_> {
    pub fn reg(&self, path: &str, index: usize) -> Option<Reg> {
        let reg = self.find_node(path)?.property("reg")?;
        let mut bus_path = parent(path);
        let mut bus = self.find_node(bus_path)?;
        let (mut address_cells, mut size_cells) = bus.cells()?;
        let stride = (address_cells + size_cells) * 4;
        let entry = reg.get(index.checked_mul(stride)?..)?;
        let mut addr = read_cells(entry, address_cells)?;
        let size = match size_cells {
            0 => 0,
            n => read_cells(entry.get(address_cells * 4..)?, n)?,
        };

        while bus_path != "/" {
            let ranges = bus.property("ranges")?;
            let up_path = parent(bus_path);
            let up = self.find_node(up_path)?;
            let (up_address_cells, up_size_cells) = up.cells()?;
            if !ranges.is_empty() {
                addr = translate(ranges, addr, address_cells, up_address_cells, size_cells)?;
            }
            bus_path = up_path;
            bus = up;
            address_cells = up_address_cells;
            size_cells = up_size_cells;
        }
        Some(Reg {
            address: usize::try_from(addr).ok()?,
            size: usize::try_from(size).ok()?,
        })
    }

    pub fn reg_address(&self, path: &str, index: usize) -> Option<usize> {
        self.reg(path, index).map(|reg| reg.address)
    }
}

fn translate(
    ranges: &[u8],
    addr: u64,
    child_cells: usize,
    parent_cells: usize,
    size_cells: usize,
) -> Option<u64> {
    let stride = (child_cells + parent_cells + size_cells) * 4;
    if stride == 0 {
        return None;
    }
    ranges.chunks_exact(stride).find_map(|entry| {
        let child = read_cells(entry, child_cells)?;
        let parent = read_cells(entry.get(child_cells * 4..)?, parent_cells)?;
        let size = read_cells(entry.get((child_cells + parent_cells) * 4..)?, size_cells)?;
        let offset = addr.checked_sub(child)?;
        (offset < size)
            .then(|| parent.checked_add(offset))
            .flatten()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{qemu_virt, rpi4};

    #[test]
    fn reg_address_translates_through_soc_ranges() {
        let fdt = rpi4();
        assert_eq!(
            fdt.reg_address("/soc/serial@7e201000", 0),
            Some(0xfe20_1000)
        );
        assert_eq!(
            fdt.reg_address("/soc/watchdog@7e100000", 0),
            Some(0xfe10_0000)
        );
        assert_eq!(
            fdt.reg_address("/soc/serial@7e215040", 0),
            Some(0xfe21_5040)
        );
    }

    #[test]
    fn reg_sizes() {
        let fdt = rpi4();
        assert_eq!(
            fdt.reg("/soc/serial@7e201000", 0),
            Some(Reg {
                address: 0xfe20_1000,
                size: 0x200
            })
        );
        assert_eq!(
            fdt.reg("/soc/watchdog@7e100000", 0),
            Some(Reg {
                address: 0xfe10_0000,
                size: 0x114
            })
        );
        assert_eq!(
            qemu_virt().reg("/pl011@9000000", 0),
            Some(Reg {
                address: 0x0900_0000,
                size: 0x1000
            })
        );
    }

    #[test]
    fn reg_address_out_of_bounds_index() {
        assert!(rpi4().reg_address("/soc/serial@7e201000", 100).is_none());
    }

    #[test]
    fn translate_ranges() {
        let ranges = [
            0x7e00_0000u32,
            0x0,
            0xfe00_0000,
            0x0180_0000,
            0x4000_0000,
            0x0,
            0xff80_0000,
            0x0080_0000,
        ]
        .iter()
        .flat_map(|c| c.to_be_bytes())
        .collect::<Vec<_>>();
        assert_eq!(translate(&ranges, 0x7e20_1000, 1, 2, 1), Some(0xfe20_1000));
        assert_eq!(translate(&ranges, 0x4000_0010, 1, 2, 1), Some(0xff80_0010));
        assert_eq!(translate(&ranges, 0x7f80_0000, 1, 2, 1), None);
        assert_eq!(translate(&ranges, 0x1000, 1, 2, 1), None);
        assert_eq!(translate(&ranges, 0, 0, 0, 0), None);
    }
}
