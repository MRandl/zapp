use core::arch::asm;

pub fn halt_loop() -> ! {
    unsafe { asm!("msr daifset, #0xf", options(nomem, nostack)) };
    loop {
        unsafe { asm!("wfe", options(nomem, nostack)) };
    }
}

pub fn enable_interrupts() {
    unsafe { asm!("msr daifclr, #2", options(nostack)) };
}

pub fn disable_interrupts() {
    unsafe { asm!("msr daifset, #2", options(nostack)) };
}

pub fn without_interrupts<R>(f: impl FnOnce() -> R) -> R {
    let daif: u64;
    unsafe {
        asm!(
            "mrs {}, daif",
            "msr daifset, #2",
            out(reg) daif,
            options(nostack, preserves_flags),
        )
    };
    let result = f();
    unsafe { asm!("msr daif, {}", in(reg) daif, options(nostack, preserves_flags)) };
    result
}

pub fn wait_for_interrupt() {
    unsafe { asm!("wfi", options(nostack, preserves_flags)) };
}
