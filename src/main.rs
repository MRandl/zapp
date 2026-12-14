#![no_std]
#![no_main]

#[macro_use]
mod console;
mod arch;
mod board;
mod drivers;
mod hw;
mod irq;
mod sync;

use core::{
    panic::PanicInfo,
    sync::atomic::{AtomicBool, Ordering},
};

use crate::{arch::halt_loop, board::Board};

#[unsafe(no_mangle)]
pub extern "C" fn kmain(dtb: usize) -> ! {
    arch::exceptions::init(report_exception);
    let fdt = match board::Current::init(dtb) {
        Ok(fdt) => fdt,
        Err(err) => {
            kprintln!("zapp: board init failed: {err}");
            board::Current::shutdown();
        }
    };
    kprintln!(
        "zapp: booted on {}",
        fdt.property_str("/", "model").unwrap_or("an unknown board")
    );
    kprintln!("zapp: hello from EL1, we cooking so much!");    kprintln!("zapp: sayonara, shutting down");

    board::Current::shutdown();
}

fn report_exception(info: &arch::exceptions::ExceptionInfo) -> ! {
    kprintln!("EXCEPTION: {info}");
    halt_loop()
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    static PANICKING: AtomicBool = AtomicBool::new(false);
    if !PANICKING.swap(true, Ordering::Relaxed) {
        kprintln!("PANIC: {info}");
    }
    halt_loop()
}
