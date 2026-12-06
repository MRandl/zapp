pub mod exceptions;
#[cfg(feature = "psci")]
pub mod psci;

use core::arch::{asm, global_asm};

global_asm!(include_str!("boot.s"));

pub fn halt_loop() -> ! {
    unsafe { asm!("msr daifset, #0xf", options(nomem, nostack)) };
    loop {
        unsafe { asm!("wfe", options(nomem, nostack)) };
    }
}
