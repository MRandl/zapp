use core::{
    arch::{asm, global_asm},
    fmt, mem,
    sync::atomic::{AtomicBool, Ordering},
};

use super::cpu::halt_loop;
use crate::sync::Once;

#[repr(C)]
struct TrapFrame {
    x: [u64; 31],
    elr: u64,
    spsr: u64,
    _pad: u64,
}

const FRAME_SIZE: usize = mem::size_of::<TrapFrame>();
const _: () = assert!(FRAME_SIZE == 272 && FRAME_SIZE.is_multiple_of(16));

global_asm!(
    include_str!("vectors.s"),
    frame = const FRAME_SIZE,
    handler = sym handle_exception,
);

unsafe extern "C" {
    static exception_vectors: [u8; 2048];
}

pub type Report = fn(&ExceptionInfo) -> !;

static REPORT: Once<Report> = Once::new();

pub fn init(report: Report) {
    let _ = REPORT.set(report);
    let vectors = &raw const exception_vectors as u64;
    unsafe {
        asm!(
            "msr vbar_el1, {}",
            "isb",
            in(reg) vectors,
            options(nostack, preserves_flags),
        )
    };
}

const ORIGINS: [&str; 4] = [
    "current EL, SP_EL0",
    "current EL, SP_ELx",
    "lower EL, AArch64",
    "lower EL, AArch32",
];
const KINDS: [&str; 4] = ["synchronous", "IRQ", "FIQ", "SError"];

const KIND_IRQ: usize = 1;
const ORIGIN_CURRENT_SPX: usize = 1;
const ORIGIN_LOWER_AARCH64: usize = 2;

pub struct ExceptionInfo {
    kind: &'static str,
    origin: &'static str,
    esr: u64,
    elr: u64,
    far: u64,
    spsr: u64,
}

impl fmt::Display for ExceptionInfo {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "unhandled {} from {}", self.kind, self.origin)?;
        writeln!(f, "  esr  {:#018x} (ec {:#04x})", self.esr, self.esr >> 26)?;
        writeln!(f, "  elr  {:#018x}", self.elr)?;
        writeln!(f, "  far  {:#018x}", self.far)?;
        write!(f, "  spsr {:#018x}", self.spsr)
    }
}

extern "C" fn handle_exception(index: u64, frame: &mut TrapFrame) {
    let index = index as usize & 0xf;
    let (kind, origin) = (index % 4, index / 4);

    if kind == KIND_IRQ && matches!(origin, ORIGIN_CURRENT_SPX | ORIGIN_LOWER_AARCH64) {
        crate::irq::dispatch();
        return;
    }

    unhandled(kind, origin, frame)
}

fn unhandled(kind: usize, origin: usize, frame: &TrapFrame) -> ! {
    static HANDLING: AtomicBool = AtomicBool::new(false);
    if HANDLING.swap(true, Ordering::Relaxed) {
        halt_loop();
    }

    let (esr, far): (u64, u64);
    unsafe {
        asm!(
            "mrs {esr}, esr_el1",
            "mrs {far}, far_el1",
            esr = out(reg) esr,
            far = out(reg) far,
            options(nomem, nostack, preserves_flags),
        )
    };

    let info = ExceptionInfo {
        kind: KINDS[kind],
        origin: ORIGINS[origin],
        esr,
        elr: frame.elr,
        far,
        spsr: frame.spsr,
    };

    let Some(report) = REPORT.get() else {
        halt_loop();
    };
    report(&info)
}
