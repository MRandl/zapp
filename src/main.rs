// src/main.rs
#![no_std]
#![no_main]

mod board;
mod drivers;
mod uart;
mod fdt;

use uart::console;

use core::{arch::global_asm, fmt::Write, panic::PanicInfo};

use crate::board::Board;

global_asm!(
    include_str!("arch/arm64/boot.s"),
    kernel_load_addr = const board::Current::KERNEL_LOAD_ADDR,
);

#[unsafe(no_mangle)]
pub extern "C" fn kmain(dtb: usize) -> ! {
    if !board::Current::init(dtb) {
        let _ = writeln!(console(), "zapp: board init failed. Is the device tree pointer reliable?");
        board::Current::shutdown();
    }
    let _ = writeln!(console(), "zapp: read the device tree blob successfully!");
    let _ = writeln!(console(), "zapp: hello from EL1, we cooking so much!");
    let _ = writeln!(console(), "zapp: sayonara, shutting down");

    board::Current::shutdown();
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let _ = writeln!(console(), "PANIC: {info}");
    loop { core::hint::spin_loop() }
}
