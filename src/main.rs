#![no_std]
#![no_main]

mod arch;
mod board;
mod drivers;

use core::{fmt::Write, panic::PanicInfo};

use crate::{arch::halt_loop, board::Board};

#[unsafe(no_mangle)]
pub extern "C" fn kmain(dtb: usize) -> ! {
    if !board::Current::init(dtb) {
        let _ = writeln!(
            board::Current::console(),
            "zapp: board init failed. Is the device tree pointer reliable?"
        );
        board::Current::shutdown();
    }
    let _ = writeln!(
        board::Current::console(),
        "zapp: read the device tree blob successfully!"
    );
    let _ = writeln!(
        board::Current::console(),
        "zapp: hello from EL1, we cooking so much!"
    );
    let _ = writeln!(board::Current::console(), "zapp: sayonara, shutting down");

    board::Current::shutdown();
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let _ = writeln!(board::Current::console(), "PANIC: {info}");
    halt_loop()
}
