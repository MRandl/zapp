use std::sync::LazyLock;

use crate::Fdt;

const RPI4_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../third_party/dtb/bcm2711-rpi-4-b.dtb"
);
pub static RPI4: LazyLock<Vec<u8>> = LazyLock::new(|| {
    std::fs::read(RPI4_PATH).unwrap_or_else(|e| panic!("cannot read {RPI4_PATH}: {e}"))
});
const QEMU_VIRT: &[u8] = include_bytes!("../testdata/qemu-virt.dtb");
const ZERO2W_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../third_party/dtb/bcm2710-rpi-zero-2-w.dtb"
);
static ZERO2W: LazyLock<Vec<u8>> = LazyLock::new(|| {
    std::fs::read(ZERO2W_PATH).unwrap_or_else(|e| panic!("cannot read {ZERO2W_PATH}: {e}"))
});

pub fn rpi4() -> Fdt<'static> {
    Fdt::from_bytes(&RPI4).expect("rpi4 dtb should parse")
}

pub fn zero2w() -> Fdt<'static> {
    Fdt::from_bytes(&ZERO2W).expect("zero 2 w dtb should parse")
}

pub fn qemu_virt() -> Fdt<'static> {
    Fdt::from_bytes(QEMU_VIRT).expect("qemu virt dtb should parse")
}
