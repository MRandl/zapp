use crate::bytes::{align4, big_endian_32, read_cstr_at_offset};
use crate::node::Node;

const FDT_MAGIC: u32 = 0xd00d_feed;
pub(crate) const HEADER_LEN: usize = 40;

const FDT_BEGIN_NODE: u32 = 1;
const FDT_END_NODE: u32 = 2;
const FDT_PROP: u32 = 3;
const FDT_NOP: u32 = 4;

#[derive(Clone, Copy)]
pub struct Fdt<'a> {
    pub(crate) structs: &'a [u8],
    pub(crate) strings: &'a [u8],
}

pub(crate) struct Prop<'a> {
    pub(crate) name: &'a [u8],
    pub(crate) value: &'a [u8],
    pub(crate) next: usize,
}

pub(crate) enum Token<'a> {
    BeginNode { name: &'a [u8], node: Node<'a> },
    EndNode,
    Prop(Prop<'a>),
    Nop,
}

pub(crate) struct Tokens<'a> {
    fdt: Fdt<'a>,
    off: usize,
}

impl<'a> Iterator for Tokens<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Token<'a>> {
        let structs = self.fdt.structs;
        let off = self.off.checked_add(4)?;
        let (token, next) = match big_endian_32(structs, self.off)? {
            FDT_BEGIN_NODE => {
                let name = read_cstr_at_offset(structs, off)?;
                let props = align4(off.checked_add(name.len() + 1)?)?;
                let node = Node {
                    fdt: self.fdt,
                    props,
                };
                (Token::BeginNode { name, node }, props)
            }
            FDT_END_NODE => (Token::EndNode, off),
            FDT_PROP => {
                let prop = self.fdt.prop_at(off)?;
                let next = prop.next;
                (Token::Prop(prop), next)
            }
            FDT_NOP => (Token::Nop, off),
            _ => return None, // FDT_END or garbage
        };
        self.off = next;
        Some(token)
    }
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

    pub(crate) fn tokens(&self, off: usize) -> Tokens<'a> {
        Tokens { fdt: *self, off }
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::RPI4;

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
}
