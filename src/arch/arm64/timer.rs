use core::arch::asm;

use fdt::{Fdt, InterruptSpec};

const COMPATIBLE: [&str; 2] = ["arm,armv8-timer", "arm,armv7-timer"];
const NONSECURE_PHYSICAL: usize = 1;

pub fn fdt_interrupt(fdt: &Fdt) -> Option<InterruptSpec> {
    let path = COMPATIBLE.iter().find_map(|c| fdt.find_compatible(c))?;
    fdt.interrupt(&path, NONSECURE_PHYSICAL)
}

pub fn frequency() -> u64 {
    let freq: u64;
    unsafe { asm!("mrs {}, cntfrq_el0", out(reg) freq, options(nomem, nostack, preserves_flags)) };
    freq & 0xffff_ffff
}

pub fn now() -> u64 {
    let ticks: u64;
    unsafe {
        asm!(
            "isb",
            "mrs {}, cntpct_el0",
            out(reg) ticks,
            options(nomem, nostack, preserves_flags),
        )
    };
    ticks
}

pub fn set_deadline(ticks: u64) {
    unsafe {
        asm!(
            "msr cntp_cval_el0, {}",
            "msr cntp_ctl_el0, {}",
            "isb",
            in(reg) ticks,
            in(reg) 1u64,
            options(nomem, nostack, preserves_flags),
        )
    };
}

pub fn disarm() {
    unsafe {
        asm!(
            "msr cntp_ctl_el0, xzr",
            "isb",
            options(nomem, nostack, preserves_flags)
        )
    };
}
