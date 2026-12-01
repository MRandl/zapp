use core::{arch::asm, fmt::Write, sync::atomic::{AtomicU8, Ordering}};

use crate::{fdt::Fdt, uart::console};

const CONDUIT_SMC: u8 = 1;
const CONDUIT_HVC: u8 = 2;

const PSCI_SYSTEM_OFF: u64 = 0x8400_0008;

static PSCI_CONDUIT: AtomicU8 = AtomicU8::new(0);

pub fn probe(fdt: &Fdt) -> bool {
    let conduit = match fdt.property_str("/psci", "method") {
        Some("smc") => CONDUIT_SMC,
        Some("hvc") => CONDUIT_HVC,
        _ => return false,
    };
    PSCI_CONDUIT.store(conduit, Ordering::Relaxed);
    true
}

pub fn system_off() {
    unsafe {
        match PSCI_CONDUIT.load(Ordering::Relaxed) {
            CONDUIT_SMC => {
                asm!("smc #0", inout("x0") PSCI_SYSTEM_OFF => _, clobber_abi("C"))
            }
            CONDUIT_HVC => {
                asm!("hvc #0", inout("x0") PSCI_SYSTEM_OFF => _, clobber_abi("C"))
            }
            _ => {
                let _ = writeln!(
                    console(),
                    "zapp: PSCI method unknown! probably problematic."
                );
            }
        }
    }
    
}