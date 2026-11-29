use crate::board::Board;

pub struct Rpi4;

impl Board for Rpi4 {
    fn shutdown() -> ! {
        // no full shutdown on Rpi boards, the kernel just loops forever
        unsafe { core::arch::asm!("msr daifset, #0xf", options(nomem, nostack)) };
        loop {
            unsafe { core::arch::asm!("wfe", options(nomem, nostack)) };
        }
    }

    const UART_BASE: usize = 0xFE20_1000;
}