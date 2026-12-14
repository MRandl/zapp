use crate::blob::{Fdt, Token};
use crate::bytes::big_endian_32;

#[derive(Clone, Copy)]
pub struct Node<'a> {
    pub(crate) fdt: Fdt<'a>,
    pub(crate) props: usize,
}

impl<'a> Node<'a> {
    pub fn property(&self, name: &str) -> Option<&'a [u8]> {
        for token in self.fdt.tokens(self.props) {
            match token {
                Token::Prop(prop) if prop.name == name.as_bytes() => return Some(prop.value),
                Token::Prop(_) | Token::Nop => {}
                Token::BeginNode { .. } | Token::EndNode => return None,
            }
        }
        None
    }

    pub fn property_str(&self, name: &str) -> Option<&'a str> {
        let value = self.property(name)?.strip_suffix(&[0])?;
        core::str::from_utf8(value).ok()
    }

    pub fn is_compatible(&self, compatible: &str) -> bool {
        self.property("compatible")
            .is_some_and(|list| list.split(|&b| b == 0).any(|c| c == compatible.as_bytes()))
    }

    pub fn property_u32(&self, name: &str) -> Option<u32> {
        let value = self.property(name)?;
        (value.len() == 4)
            .then(|| big_endian_32(value, 0))
            .flatten()
    }

    pub fn phandle(&self) -> Option<u32> {
        self.property_u32("phandle")
            .or_else(|| self.property_u32("linux,phandle"))
    }

    pub(crate) fn cells(&self) -> Option<(usize, usize)> {
        let read = |prop, default| match self.property(prop) {
            Some(value) => big_endian_32(value, 0)
                .map(|c| c as usize)
                .filter(|&c| c <= 2),
            None => Some(default),
        };
        Some((read("#address-cells", 2)?, read("#size-cells", 1)?))
    }
}
