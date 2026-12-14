use crate::blob::{Fdt, Token};
use crate::node::Node;
use crate::path::{NodePath, node_matches};

const MAX_DEPTH: usize = 16;

impl<'a> Fdt<'a> {
    pub fn find_node(&self, path: &str) -> Option<Node<'a>> {
        let mut remaining = path.trim_start_matches('/').as_bytes();
        let mut depth = 0usize; // nodes currently open
        let mut matched = 0usize; // open nodes that lie on `path`

        for token in self.tokens(0) {
            match token {
                Token::BeginNode { name, node } => {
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
                        return Some(node);
                    }
                }
                Token::EndNode => {
                    if depth == matched {
                        return None;
                    }
                    depth = depth.checked_sub(1)?;
                }
                Token::Prop(_) | Token::Nop => {}
            }
        }
        None
    }

    pub fn find_path(&self, mut pred: impl FnMut(&Node<'a>) -> bool) -> Option<NodePath> {
        let mut path = NodePath::root();
        let mut lens = [0usize; MAX_DEPTH];
        let mut depth = 0usize;

        for token in self.tokens(0) {
            match token {
                Token::BeginNode { name, node } => {
                    *lens.get_mut(depth)? = path.len;
                    if depth > 0 {
                        path.push(name)?;
                    }
                    depth += 1;

                    if pred(&node) {
                        return Some(path);
                    }
                }
                Token::EndNode => {
                    depth = depth.checked_sub(1)?;
                    path.len = lens[depth];
                }
                Token::Prop(_) | Token::Nop => {}
            }
        }
        None
    }

    pub fn find_compatible(&self, compatible: &str) -> Option<NodePath> {
        self.find_path(|node| node.is_compatible(compatible))
    }

    pub fn path_of_phandle(&self, phandle: u32) -> Option<NodePath> {
        self.find_path(|node| node.phandle() == Some(phandle))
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
}

#[cfg(test)]
mod tests {
    use crate::fixtures::{qemu_virt, rpi4, zero2w};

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
    fn find_paths() {
        let fdt = rpi4();
        assert_eq!(
            fdt.find_compatible("arm,gic-400").as_deref(),
            Some("/soc/interrupt-controller@40041000")
        );
        assert_eq!(fdt.find_compatible("brcm,bcm2711").as_deref(), Some("/"));
        assert!(fdt.find_compatible("nope,nope").is_none());
        assert_eq!(
            fdt.path_of_phandle(1).as_deref(),
            Some("/soc/interrupt-controller@40041000")
        );
        assert_eq!(
            qemu_virt().find_compatible("arm,cortex-a15-gic").as_deref(),
            Some("/intc@8000000")
        );
    }

    #[test]
    fn find_path_restores_path_after_siblings() {
        let fdt = zero2w();
        assert_eq!(
            fdt.find_compatible("arm,armv7-timer").as_deref(),
            Some("/timer")
        );
        assert_eq!(
            fdt.find_compatible("brcm,bcm2836-l1-intc").as_deref(),
            Some("/soc/interrupt-controller@40000000")
        );
    }
}
