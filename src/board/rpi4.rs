use crate::board::Board;

pub struct Rpi4;

impl Board for Rpi4 {
    fn shutdown() -> ! {
        // no full shutdown on Rpi boards, so we just make the kernel loop forever
        unsafe { core::arch::asm!("msr daifset, #0xf", options(nomem, nostack)) };
        loop {
            unsafe { core::arch::asm!("wfe", options(nomem, nostack)) };
        }
    }

    const KERNEL_LOAD_ADDR: usize = 0x0008_0000;
    const UART_BASE: usize = 0xFE20_1000;
}
