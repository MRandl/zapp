#![no_std]
#![no_main]

#[macro_use]
mod console;
mod arch;
mod board;
mod drivers;
mod hw;

use core::{
    panic::PanicInfo,
    sync::atomic::{AtomicBool, Ordering},
};

use crate::{arch::halt_loop, board::Board};

#[unsafe(no_mangle)]
pub extern "C" fn kmain(dtb: usize) -> ! {
    arch::exceptions::init();
    if let Err(err) = board::Current::init(dtb) {
        kprintln!("zapp: board init failed: {err}");
        board::Current::shutdown();
    }
    kprintln!("zapp: read the device tree blob successfully!");
    kprintln!("zapp: hello from EL1, we cooking so much!");
    kprintln!("zapp: sayonara, shutting down");

    board::Current::shutdown();
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    static PANICKING: AtomicBool = AtomicBool::new(false);
    if !PANICKING.swap(true, Ordering::Relaxed) {
        kprintln!("PANIC: {info}");
    }
    halt_loop()
}
