use core::arch::asm;

use fdt::Fdt;

use crate::sync::Once;

enum Conduit {
    Smc,
    Hvc,
}

const PSCI_SYSTEM_OFF: u64 = 0x8400_0008;

static PSCI_CONDUIT: Once<Conduit> = Once::new();

pub fn probe(fdt: &Fdt) -> bool {
    let conduit = match fdt.property_str("/psci", "method") {
        Some("smc") => Conduit::Smc,
        Some("hvc") => Conduit::Hvc,
        _ => return false,
    };
    PSCI_CONDUIT.set(conduit).is_ok()
}

pub fn system_off() {
    unsafe {
        match PSCI_CONDUIT.get() {
            Some(Conduit::Smc) => {
                asm!("smc #0", inout("x0") PSCI_SYSTEM_OFF => _, clobber_abi("C"))
            }
            Some(Conduit::Hvc) => {
                asm!("hvc #0", inout("x0") PSCI_SYSTEM_OFF => _, clobber_abi("C"))
            }
            None => {}
        }
    }
}
