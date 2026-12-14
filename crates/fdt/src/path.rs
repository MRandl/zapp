const MAX_PATH_LEN: usize = 256;

#[derive(Clone, Copy)]
pub struct NodePath {
    buf: [u8; MAX_PATH_LEN],
    pub(crate) len: usize,
}

impl NodePath {
    pub(crate) const fn root() -> Self {
        Self {
            buf: [0; MAX_PATH_LEN],
            len: 0,
        }
    }

    pub(crate) fn push(&mut self, name: &[u8]) -> Option<()> {
        core::str::from_utf8(name).ok()?;
        let end = self.len.checked_add(1 + name.len())?;
        let dst = self.buf.get_mut(self.len..end)?;
        dst[0] = b'/';
        dst[1..].copy_from_slice(name);
        self.len = end;
        Some(())
    }

    pub fn as_str(&self) -> &str {
        match self.len {
            0 => "/",
            len => core::str::from_utf8(&self.buf[..len]).unwrap_or("/"),
        }
    }
}

impl core::ops::Deref for NodePath {
    type Target = str;

    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl core::fmt::Debug for NodePath {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Debug::fmt(self.as_str(), f)
    }
}

/// Does a node named `name` (possibly `foo@unit`) match path component `comp`?
/// A component without a unit address matches any unit address.
pub(crate) fn node_matches(name: &[u8], comp: &[u8]) -> bool {
    name == comp || (!comp.contains(&b'@') && name.split(|&b| b == b'@').next() == Some(comp))
}

pub(crate) fn parent(path: &str) -> &str {
    let path = path.trim_end_matches('/');
    match path.rfind('/') {
        Some(0) | None => "/",
        Some(i) => &path[..i],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn node_paths() {
        let mut path = NodePath::root();
        assert_eq!(path.as_str(), "/");
        path.push(b"soc").unwrap();
        path.push(b"serial@7e201000").unwrap();
        assert_eq!(path.as_str(), "/soc/serial@7e201000");
        assert!(path.push(&[b'x'; MAX_PATH_LEN]).is_none());
        assert!(path.push(&[0xff]).is_none());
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
}
