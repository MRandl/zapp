use core::arch::asm;

use crate::board::Board;

pub struct QemuVirt;

impl Board for QemuVirt {
    fn shutdown() -> ! {
        const PSCI_SYSTEM_OFF: u64 = 0x8400_0008;
        const EL2_MASK: u64 = 0xf << 8;

        unsafe {

            // read the chip's supported exception levels
            let id_aa64pfr0: u64;
            asm!(
                "mrs {}, ID_AA64PFR0_EL1",
                out(reg) id_aa64pfr0,
                options(nomem, nostack, preserves_flags),
            );

            // if el2 available, skip it and escalate to the secure monitor (smc). 
            // otherwise the hypervisor (hvc) will accept the shutdown call.
            if id_aa64pfr0 & EL2_MASK != 0 {
                asm!("smc #0", inout("x0") PSCI_SYSTEM_OFF => _, clobber_abi("C"));
            } else {
                asm!("hvc #0", inout("x0") PSCI_SYSTEM_OFF => _, clobber_abi("C"));
            }

            // somehow shutdown failed, enter uninterruptible low-power state instead.
            // should be unreachable, but needed to compile properly
            // and handle freak situations.
            asm!("msr daifset, #0xf", options(nomem, nostack));
            loop {
                asm!("wfe", options(nomem, nostack));
            }
        }
    }

    const KERNEL_LOAD_ADDR: usize = 0x4008_0000;
    const UART_BASE: usize = 0x0900_0000;
}
