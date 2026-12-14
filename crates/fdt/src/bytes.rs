pub(crate) fn big_endian_32(buf: &[u8], off: usize) -> Option<u32> {
    let bytes = buf.get(off..off.checked_add(4)?)?;
    Some(u32::from_be_bytes(bytes.try_into().ok()?))
}

pub(crate) fn align4(n: usize) -> Option<usize> {
    Some(n.checked_add(3)? & !3)
}

/// bytes up to (not including) the first NUL starting at `off`.
pub(crate) fn read_cstr_at_offset(buf: &[u8], off: usize) -> Option<&[u8]> {
    let rest = buf.get(off..)?;
    let len = rest.iter().position(|&b| b == 0)?;
    Some(&rest[..len])
}

pub(crate) fn read_cells(buf: &[u8], cells: usize) -> Option<u64> {
    match cells {
        1 => big_endian_32(buf, 0).map(u64::from),
        2 => Some(u64::from(big_endian_32(buf, 0)?) << 32 | u64::from(big_endian_32(buf, 4)?)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
