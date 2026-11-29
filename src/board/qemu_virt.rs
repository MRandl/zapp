use crate::board::Board;

pub struct QemuVirt;

impl Board for QemuVirt {
    fn shutdown() -> ! {
        const PSCI_SYSTEM_OFF: u64 = 0x8400_0008;
        unsafe {
            core::arch::asm!(
                "hvc #0",
                inout("x0") PSCI_SYSTEM_OFF => _,
                clobber_abi("C"),
            );
            core::arch::asm!("msr daifset, #0xf", options(nomem, nostack));
            loop {
                core::arch::asm!("wfe", options(nomem, nostack));
            }
        }
    }

    const KERNEL_LOAD_ADDR: usize = 0x4008_0000;
    const UART_BASE: usize = 0x0900_0000;
}
