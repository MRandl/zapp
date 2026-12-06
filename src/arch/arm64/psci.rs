use core::{
    arch::asm,
    sync::atomic::{AtomicU8, Ordering},
};

use fdt::Fdt;

#[derive(Clone, Copy)]
#[repr(u8)]
enum Conduit {
    Smc = 1,
    Hvc = 2,
}

const PSCI_SYSTEM_OFF: u64 = 0x8400_0008;

static PSCI_CONDUIT: AtomicU8 = AtomicU8::new(0);

pub fn probe(fdt: &Fdt) -> bool {
    let conduit = match fdt.property_str("/psci", "method") {
        Some("smc") => Conduit::Smc,
        Some("hvc") => Conduit::Hvc,
        _ => return false,
    };
    PSCI_CONDUIT.store(conduit as u8, Ordering::Relaxed);
    true
}

pub fn system_off() {
    const SMC: u8 = Conduit::Smc as u8;
    const HVC: u8 = Conduit::Hvc as u8;
    unsafe {
        match PSCI_CONDUIT.load(Ordering::Relaxed) {
            SMC => asm!("smc #0", inout("x0") PSCI_SYSTEM_OFF => _, clobber_abi("C")),
            HVC => asm!("hvc #0", inout("x0") PSCI_SYSTEM_OFF => _, clobber_abi("C")),
            _ => {}
        }
    }
}
