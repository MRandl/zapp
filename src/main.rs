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
mod time;

use core::{
    panic::PanicInfo,
    sync::atomic::{AtomicBool, Ordering},
};

use crate::{arch::halt_loop, board::Board};

const TICK_HZ: u64 = 4;
const DEMO_TICKS: u64 = 10;

#[unsafe(no_mangle)]
pub extern "C" fn kmain(dtb: usize) -> ! {
    arch::exceptions::init(report_exception);
    let platform = match board::Current::init(dtb) {
        Ok(platform) => platform,
        Err(err) => {
            kprintln!("zapp: board init failed: {err}");
            board::Current::shutdown();
        }
    };
    kprintln!("zapp: booted on {}", platform.model);
    kprintln!("zapp: hello from EL1, we cooking so much!");

    if let Err(err) = time::start_periodic(platform.timer_irq, TICK_HZ) {
        kprintln!("zapp: timer init failed: {err}");
        board::Current::shutdown();
    }
    arch::enable_interrupts();

    let mut seen: u64 = 0;
    while seen < DEMO_TICKS {
        arch::wait_for_interrupt();
        let now = time::ticks();
        if now != seen {
            seen = now;
            kprintln!("zapp: woken up by timer tick {seen}");
        }
    }

    arch::disable_interrupts();
    time::stop();
    kprintln!("zapp: sayonara, shutting down");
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
