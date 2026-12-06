#![cfg_attr(not(test), no_std)]

const FDT_MAGIC: u32 = 0xd00d_feed;
const HEADER_LEN: usize = 40;

const FDT_BEGIN_NODE: u32 = 1;
const FDT_END_NODE: u32 = 2;
const FDT_PROP: u32 = 3;
const FDT_NOP: u32 = 4;

#[derive(Clone, Copy)]
pub struct Fdt<'a> {
    structs: &'a [u8],
    strings: &'a [u8],
}

#[derive(Clone, Copy)]
pub struct Node<'a> {
    fdt: Fdt<'a>,
    props: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reg {
    pub address: usize,
    pub size: usize,
}

struct Prop<'a> {
    name: &'a [u8],
    value: &'a [u8],
    next: usize,
}

fn big_endian_32(buf: &[u8], off: usize) -> Option<u32> {
    let bytes = buf.get(off..off.checked_add(4)?)?;
    Some(u32::from_be_bytes(bytes.try_into().ok()?))
}

fn align4(n: usize) -> Option<usize> {
    Some(n.checked_add(3)? & !3)
}

/// bytes up to (not including) the first NUL starting at `off`.
fn read_cstr_at_offset(buf: &[u8], off: usize) -> Option<&[u8]> {
    let rest = buf.get(off..)?;
    let len = rest.iter().position(|&b| b == 0)?;
    Some(&rest[..len])
}

/// Does a node named `name` (possibly `foo@unit`) match path component `comp`?
/// A component without a unit address matches any unit address.
fn node_matches(name: &[u8], comp: &[u8]) -> bool {
    name == comp || (!comp.contains(&b'@') && name.split(|&b| b == b'@').next() == Some(comp))
}

fn parent(path: &str) -> &str {
    let path = path.trim_end_matches('/');
    match path.rfind('/') {
        Some(0) | None => "/",
        Some(i) => &path[..i],
    }
}

fn read_cells(buf: &[u8], cells: usize) -> Option<u64> {
    match cells {
        1 => big_endian_32(buf, 0).map(u64::from),
        2 => Some(u64::from(big_endian_32(buf, 0)?) << 32 | u64::from(big_endian_32(buf, 4)?)),
        _ => None,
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

impl<'a> Fdt<'a> {
    /// # Safety
    ///
    /// `addr` must point to memory that is readable for the blob's whole `totalsize`
    /// and stays valid and unmodified for as long as the returned `Fdt` is used.
    pub unsafe fn from_addr(addr: usize) -> Option<Self> {
        if addr == 0 || !addr.is_multiple_of(4) {
            return None;
        }
        let header = unsafe { core::slice::from_raw_parts(addr as *const u8, HEADER_LEN) };
        if big_endian_32(header, 0)? != FDT_MAGIC {
            return None;
        }
        let total = big_endian_32(header, 4)? as usize;
        if total < HEADER_LEN {
            return None;
        }
        addr.checked_add(total)?;
        let blob = unsafe { core::slice::from_raw_parts(addr as *const u8, total) };
        Self::from_bytes(blob)
    }

    pub fn from_bytes(blob: &'a [u8]) -> Option<Self> {
        if big_endian_32(blob, 0)? != FDT_MAGIC {
            return None;
        }
        // last_comp_version: we understand the v16 structure block (v17 is compatible).
        if big_endian_32(blob, 24)? > 16 {
            return None;
        }
        let off_struct = big_endian_32(blob, 8)? as usize;
        let off_strings = big_endian_32(blob, 12)? as usize;
        let size_strings = big_endian_32(blob, 32)? as usize;
        let size_struct = big_endian_32(blob, 36)? as usize;

        Some(Self {
            structs: blob.get(off_struct..off_struct.checked_add(size_struct)?)?,
            strings: blob.get(off_strings..off_strings.checked_add(size_strings)?)?,
        })
    }

    fn prop_at(&self, off: usize) -> Option<Prop<'a>> {
        let len = big_endian_32(self.structs, off)? as usize;
        let name_off = big_endian_32(self.structs, off.checked_add(4)?)? as usize;
        let value_off = off.checked_add(8)?;
        let value_end = value_off.checked_add(len)?;
        Some(Prop {
            name: read_cstr_at_offset(self.strings, name_off)?,
            value: self.structs.get(value_off..value_end)?,
            next: align4(value_end)?,
        })
    }

    pub fn find_node(&self, path: &str) -> Option<Node<'a>> {
        let mut remaining = path.trim_start_matches('/').as_bytes();
        let mut depth = 0usize; // nodes currently open
        let mut matched = 0usize; // open nodes that lie on `path`
        let mut off = 0usize;

        loop {
            let token = big_endian_32(self.structs, off)?;
            off = off.checked_add(4)?;
            match token {
                FDT_BEGIN_NODE => {
                    let name = read_cstr_at_offset(self.structs, off)?;
                    off = align4(off.checked_add(name.len() + 1)?)?;

                    if depth == 0 {
                        matched = 1;
                    } else if depth == matched {
                        let (comp, rest) = match remaining.iter().position(|&b| b == b'/') {
                            Some(i) => (&remaining[..i], &remaining[i + 1..]),
                            None => (remaining, &[][..]),
                        };
                        if node_matches(name, comp) {
                            matched += 1;
                            remaining = rest;
                        }
                    }
                    depth += 1;

                    if depth == matched && remaining.is_empty() {
                        return Some(Node {
                            fdt: *self,
                            props: off,
                        });
                    }
                }
                FDT_END_NODE => {
                    if depth == matched {
                        return None;
                    }
                    depth = depth.checked_sub(1)?;
                }
                FDT_PROP => off = self.prop_at(off)?.next,
                FDT_NOP => {}
                _ => return None, // FDT_END or garbage
            }
        }
    }

    pub fn property(&self, path: &str, prop: &str) -> Option<&'a [u8]> {
        self.find_node(path)?.property(prop)
    }

    pub fn property_str(&self, path: &str, prop: &str) -> Option<&'a str> {
        self.find_node(path)?.property_str(prop)
    }

    pub fn is_compatible(&self, path: &str, compatible: &str) -> bool {
        self.find_node(path)
            .is_some_and(|node| node.is_compatible(compatible))
    }

    pub fn alias(&self, name: &str) -> Option<&'a str> {
        self.property_str("/aliases", name)
    }

    pub fn stdout_path(&self) -> Option<&'a str> {
        let path = self
            .property_str("/chosen", "stdout-path")?
            .split(':')
            .next()?;
        if path.starts_with('/') {
            Some(path)
        } else {
            self.alias(path)
        }
    }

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

impl<'a> Node<'a> {
    pub fn property(&self, name: &str) -> Option<&'a [u8]> {
        let mut off = self.props;
        loop {
            match big_endian_32(self.fdt.structs, off)? {
                FDT_PROP => {
                    let prop = self.fdt.prop_at(off.checked_add(4)?)?;
                    if prop.name == name.as_bytes() {
                        return Some(prop.value);
                    }
                    off = prop.next;
                }
                FDT_NOP => off = off.checked_add(4)?,
                _ => return None,
            }
        }
    }

    pub fn property_str(&self, name: &str) -> Option<&'a str> {
        let value = self.property(name)?.strip_suffix(&[0])?;
        core::str::from_utf8(value).ok()
    }

    pub fn is_compatible(&self, compatible: &str) -> bool {
        self.property("compatible")
            .is_some_and(|list| list.split(|&b| b == 0).any(|c| c == compatible.as_bytes()))
    }

    fn cells(&self) -> Option<(usize, usize)> {
        let read = |prop, default| match self.property(prop) {
            Some(value) => big_endian_32(value, 0)
                .map(|c| c as usize)
                .filter(|&c| c <= 2),
            None => Some(default),
        };
        Some((read("#address-cells", 2)?, read("#size-cells", 1)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::LazyLock;

    const RPI4_PATH: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../third_party/dtb/bcm2711-rpi-4-b.dtb"
    );
    static RPI4: LazyLock<Vec<u8>> = LazyLock::new(|| {
        std::fs::read(RPI4_PATH).unwrap_or_else(|e| panic!("cannot read {RPI4_PATH}: {e}"))
    });
    const QEMU_VIRT: &[u8] = include_bytes!("../testdata/qemu-virt.dtb");

    fn rpi4() -> Fdt<'static> {
        Fdt::from_bytes(&RPI4).expect("rpi4 dtb should parse")
    }

    fn qemu_virt() -> Fdt<'static> {
        Fdt::from_bytes(QEMU_VIRT).expect("qemu virt dtb should parse")
    }

    #[test]
    fn rejects_bad_magic() {
        let mut blob = RPI4.to_vec();
        blob[0] ^= 0xff;
        assert!(Fdt::from_bytes(&blob).is_none());
    }

    #[test]
    fn rejects_truncated_blob() {
        assert!(Fdt::from_bytes(&RPI4[..HEADER_LEN]).is_none());
        assert!(Fdt::from_bytes(&RPI4[..3]).is_none());
        assert!(Fdt::from_bytes(&[]).is_none());
    }

    #[test]
    fn rejects_incompatible_version() {
        let mut blob = RPI4.to_vec();
        blob[24..28].copy_from_slice(&17u32.to_be_bytes());
        assert!(Fdt::from_bytes(&blob).is_none());
    }

    #[test]
    fn from_addr_rejects_null_and_misaligned() {
        assert!(unsafe { Fdt::from_addr(0) }.is_none());
        assert!(unsafe { Fdt::from_addr(RPI4.as_ptr() as usize | 1) }.is_none());
    }

    #[test]
    fn root_properties() {
        let fdt = rpi4();
        assert_eq!(
            fdt.property_str("/", "model"),
            Some("Raspberry Pi 4 Model B")
        );
        assert!(fdt.is_compatible("/", "brcm,bcm2711"));
        assert!(fdt.is_compatible("/", "raspberrypi,4-model-b"));
        assert!(!fdt.is_compatible("/", "brcm,bcm"));
    }

    #[test]
    fn missing_nodes_and_properties() {
        let fdt = rpi4();
        assert!(fdt.property("/nope", "compatible").is_none());
        assert!(fdt.property("/soc", "nope").is_none());
        assert!(fdt.property("/soc/serial@deadbeef", "reg").is_none());
        assert!(!fdt.is_compatible("/nope", "arm,pl011"));
    }

    #[test]
    fn node_lookup() {
        let fdt = rpi4();
        let soc = fdt.find_node("/soc").expect("soc node");
        assert!(soc.property("ranges").is_some());
        assert!(soc.property("reg").is_none());
        assert!(
            fdt.find_node("/")
                .is_some_and(|root| root.is_compatible("brcm,bcm2711"))
        );
        assert!(
            fdt.find_node("")
                .is_some_and(|root| root.is_compatible("brcm,bcm2711"))
        );
        assert!(
            fdt.find_node("/soc/")
                .is_some_and(|node| node.property("ranges").is_some())
        );
        assert!(fdt.find_node("/nope").is_none());
        assert!(fdt.find_node("/soc/nope").is_none());
    }

    #[test]
    fn node_properties_stop_at_children() {
        let fdt = rpi4();
        let root = fdt.find_node("/").expect("root node");
        assert!(root.property("ranges").is_none());
        assert!(root.property("stdout-path").is_none());
    }

    #[test]
    fn aliases_and_stdout() {
        let fdt = rpi4();
        assert_eq!(fdt.alias("uart0"), Some("/soc/serial@7e201000"));
        assert_eq!(fdt.alias("watchdog"), Some("/soc/watchdog@7e100000"));
        assert_eq!(fdt.stdout_path(), Some("/soc/serial@7e215040"));
    }

    #[test]
    fn compatible_lookup() {
        let fdt = rpi4();
        assert!(fdt.is_compatible("/soc/serial@7e201000", "arm,pl011"));
        assert!(!fdt.is_compatible("/soc/serial@7e215040", "arm,pl011"));
        assert!(fdt.is_compatible("/soc/watchdog@7e100000", "brcm,bcm2835-pm-wdt"));
    }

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
    fn qemu_virt_machine() {
        let fdt = qemu_virt();
        assert!(fdt.is_compatible("/", "linux,dummy-virt"));
        assert_eq!(fdt.property_str("/psci", "method"), Some("hvc"));
        assert!(fdt.is_compatible("/psci", "arm,psci"));
    }

    #[test]
    fn qemu_virt_console() {
        let fdt = qemu_virt();
        assert_eq!(fdt.stdout_path(), Some("/pl011@9000000"));
        assert_eq!(fdt.alias("serial0"), Some("/pl011@9000000"));
        assert!(fdt.is_compatible("/pl011@9000000", "arm,pl011"));
        assert_eq!(fdt.reg_address("/pl011@9000000", 0), Some(0x0900_0000));
    }

    #[test]
    fn node_matching() {
        assert!(node_matches(b"serial@7e201000", b"serial@7e201000"));
        assert!(node_matches(b"serial@7e201000", b"serial"));
        assert!(!node_matches(b"serial@7e201000", b"serial@7e215040"));
        assert!(!node_matches(b"serial", b"seria"));
        assert!(!node_matches(b"serial0", b"serial"));
    }

    #[test]
    fn parent_paths() {
        assert_eq!(parent("/soc/serial@7e201000"), "/soc");
        assert_eq!(parent("/soc/"), "/");
        assert_eq!(parent("/soc"), "/");
        assert_eq!(parent("/"), "/");
        assert_eq!(parent(""), "/");
    }

    #[test]
    fn cells() {
        assert_eq!(read_cells(&[0, 0, 0, 7], 1), Some(7));
        assert_eq!(
            read_cells(&[0, 0, 0, 1, 0, 0, 0, 2], 2),
            Some(0x1_0000_0002)
        );
        assert_eq!(read_cells(&[0, 0, 0, 1], 2), None);
        assert_eq!(read_cells(&[0; 12], 3), None);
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
