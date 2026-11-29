// src/main.rs
#![no_std]
#![no_main]

mod board;
mod drivers;
mod uart;

use uart::console;

use core::{arch::global_asm, fmt::Write, panic::PanicInfo};

use crate::board::Board;

global_asm!(
    include_str!("arch/arm64/boot.s"),
    kernel_load_addr = const board::Current::KERNEL_LOAD_ADDR,
);

#[unsafe(no_mangle)]
pub extern "C" fn kmain(dtb: usize) -> ! {
    let _ = writeln!(console(), "zapp: hello from EL1, dtb at {dtb:#x}");
    board::Current::shutdown();
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let _ = writeln!(console(), "PANIC: {info}");
    loop { core::hint::spin_loop() }
}
