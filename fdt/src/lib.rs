#![cfg_attr(not(test), no_std)]

const FDT_MAGIC: u32 = 0xd00d_feed;
const HEADER_LEN: usize = 40;

const FDT_BEGIN_NODE: u32 = 1;
const FDT_END_NODE: u32 = 2;
const FDT_PROP: u32 = 3;
const FDT_NOP: u32 = 4;

pub struct Fdt<'a> {
    structs: &'a [u8],
    strings: &'a [u8],
}

fn big_endian_32(buf: &[u8], off: usize) -> Option<u32> {
    let bytes = buf.get(off..off.checked_add(4)?)?;
    Some(u32::from_be_bytes(bytes.try_into().ok()?))
}

fn align4(n: usize) -> usize {
    (n + 3) & !3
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
    path.rfind('/').map_or("", |i| &path[..i])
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
        let parent = read_cells(&entry[child_cells * 4..], parent_cells)?;
        let size = read_cells(&entry[(child_cells + parent_cells) * 4..], size_cells)?;
        let offset = addr.checked_sub(child)?;
        (offset < size)
            .then(|| parent.checked_add(offset))
            .flatten()
    })
}

impl<'a> Fdt<'a> {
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

    pub fn property(&self, path: &str, prop: &str) -> Option<&'a [u8]> {
        let mut remaining = path.trim_start_matches('/').as_bytes();
        let mut depth = 0usize; // nodes currently open
        let mut matched = 0usize; // open nodes that lie on `path`
        let mut off = 0usize;

        loop {
            let token = big_endian_32(self.structs, off)?;
            off += 4;
            match token {
                FDT_BEGIN_NODE => {
                    let name = read_cstr_at_offset(self.structs, off)?;
                    off = align4(off + name.len() + 1);

                    if depth == 0 {
                        matched = 1;
                    } else if depth == matched && !remaining.is_empty() {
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
                }
                FDT_END_NODE => {
                    if depth == matched {
                        return None;
                    }
                    depth = depth.checked_sub(1)?;
                }
                FDT_PROP => {
                    let len = big_endian_32(self.structs, off)? as usize;
                    let name_off = big_endian_32(self.structs, off + 4)? as usize;
                    let value_off = off + 8;
                    let value = self.structs.get(value_off..value_off.checked_add(len)?)?;
                    off = align4(value_off + len);

                    if depth == matched
                        && remaining.is_empty()
                        && read_cstr_at_offset(self.strings, name_off)? == prop.as_bytes()
                    {
                        return Some(value);
                    }
                }
                FDT_NOP => {}
                _ => return None, // FDT_END or garbage
            }
        }
    }

    pub fn property_str(&self, path: &str, prop: &str) -> Option<&'a str> {
        let value = self.property(path, prop)?.strip_suffix(&[0])?;
        core::str::from_utf8(value).ok()
    }

    pub fn is_compatible(&self, path: &str, compatible: &str) -> bool {
        self.property(path, "compatible")
            .is_some_and(|list| list.split(|&b| b == 0).any(|c| c == compatible.as_bytes()))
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

    fn cells(&self, path: &str) -> Option<(usize, usize)> {
        let read = |prop, default| match self.property(path, prop) {
            Some(value) => big_endian_32(value, 0).map(|c| c as usize),
            None => Some(default),
        };
        Some((read("#address-cells", 2)?, read("#size-cells", 1)?))
    }

    pub fn reg_address(&self, path: &str, index: usize) -> Option<usize> {
        let reg = self.property(path, "reg")?;
        let mut bus = parent(path);
        let (mut child_cells, size_cells) = self.cells(bus)?;
        let stride = (child_cells + size_cells) * 4;
        let mut addr = read_cells(reg.get(index.checked_mul(stride)?..)?, child_cells)?;

        while !bus.is_empty() {
            let ranges = self.property(bus, "ranges")?;
            let up = parent(bus);
            let (parent_cells, _) = self.cells(up)?;
            let (_, bus_size_cells) = self.cells(bus)?;
            if !ranges.is_empty() {
                addr = translate(ranges, addr, child_cells, parent_cells, bus_size_cells)?;
            }
            bus = up;
            child_cells = parent_cells;
        }
        usize::try_from(addr).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RPI4: &[u8] = include_bytes!("../../dtb/bcm2711-rpi-4-b.dtb");

    fn rpi4() -> Fdt<'static> {
        Fdt::from_bytes(RPI4).expect("rpi4 dtb should parse")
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
    fn reg_address_out_of_bounds_index() {
        assert!(rpi4().reg_address("/soc/serial@7e201000", 100).is_none());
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
        assert_eq!(parent("/soc/"), "");
        assert_eq!(parent("/soc"), "");
        assert_eq!(parent("/"), "");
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
