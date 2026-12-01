pub mod psci;

use core::arch::{asm, global_asm};

use crate::board::Board;

global_asm!(
    include_str!("boot.s"),
    kernel_load_addr = const crate::board::Current::KERNEL_LOAD_ADDR,
);

pub fn halt_loop() -> ! {
    unsafe { asm!("msr daifset, #0xf", options(nomem, nostack)) };
    loop {
        unsafe { asm!("wfe", options(nomem, nostack)) };
    }
}
