use core::arch::asm;
use core::fmt::Write;
use core::sync::atomic::{AtomicU8, Ordering};

use crate::board::Board;
use crate::fdt::Fdt;
use crate::uart::console;

pub struct QemuVirt;

const RAM_BASE: usize = 0x4000_0000;

const CONDUIT_SMC: u8 = 1;
const CONDUIT_HVC: u8 = 2;

static PSCI_CONDUIT: AtomicU8 = AtomicU8::new(0);

impl Board for QemuVirt {
    fn init(dtb: usize) -> bool {
        let addr = if dtb != 0 { dtb } else { RAM_BASE };
        let Some(fdt) = (unsafe { Fdt::from_addr(addr) }) else {
            return false;
        };
        let conduit = match fdt.property_str("/psci", "method") {
            Some("smc") => CONDUIT_SMC,
            Some("hvc") => CONDUIT_HVC,
            _ => return false,
        };
        PSCI_CONDUIT.store(conduit, Ordering::Relaxed);
        true
    }

    fn shutdown() -> ! {
        const PSCI_SYSTEM_OFF: u64 = 0x8400_0008;

        unsafe {
            match PSCI_CONDUIT.load(Ordering::Relaxed) {
                CONDUIT_SMC => {
                    asm!("smc #0", inout("x0") PSCI_SYSTEM_OFF => _, clobber_abi("C"))
                }
                CONDUIT_HVC => {
                    asm!("hvc #0", inout("x0") PSCI_SYSTEM_OFF => _, clobber_abi("C"))
                }
                _ => {
                    let _ = writeln!(console(), "zapp: PSCI method unknown! probably problematic.");
                }
            }

            // PSCI missing or SYSTEM_OFF failed: park in an uninterruptible low-power loop
            asm!("msr daifset, #0xf", options(nomem, nostack));
            loop {
                asm!("wfe", options(nomem, nostack));
            }
        }
    }

    const KERNEL_LOAD_ADDR: usize = 0x4020_0000;
    const UART_BASE: usize = 0x0900_0000;
}
