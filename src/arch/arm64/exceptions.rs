use core::{
    arch::{asm, global_asm},
    fmt, mem, ptr,
    sync::atomic::{AtomicBool, AtomicPtr, Ordering},
};

use super::halt_loop;

#[repr(C)]
pub struct TrapFrame {
    pub x: [u64; 31],
    pub elr: u64,
    pub spsr: u64,
    _pad: u64,
}

const FRAME_SIZE: usize = mem::size_of::<TrapFrame>();
const _: () = assert!(FRAME_SIZE == 272 && FRAME_SIZE.is_multiple_of(16));

global_asm!(
    r#"
.section .text.vectors, "ax"
.macro vector_entry index
    .balign 0x80
    sub   sp, sp, #{frame}
    stp   x0, x1, [sp, #0]
    mov   x0, #\index
    b     exception_common
.endm

.balign 2048
.global exception_vectors
exception_vectors:
    vector_entry 0
    vector_entry 1
    vector_entry 2
    vector_entry 3
    vector_entry 4
    vector_entry 5
    vector_entry 6
    vector_entry 7
    vector_entry 8
    vector_entry 9
    vector_entry 10
    vector_entry 11
    vector_entry 12
    vector_entry 13
    vector_entry 14
    vector_entry 15

exception_common:
    stp   x2, x3, [sp, #16]
    stp   x4, x5, [sp, #32]
    stp   x6, x7, [sp, #48]
    stp   x8, x9, [sp, #64]
    stp   x10, x11, [sp, #80]
    stp   x12, x13, [sp, #96]
    stp   x14, x15, [sp, #112]
    stp   x16, x17, [sp, #128]
    stp   x18, x19, [sp, #144]
    stp   x20, x21, [sp, #160]
    stp   x22, x23, [sp, #176]
    stp   x24, x25, [sp, #192]
    stp   x26, x27, [sp, #208]
    stp   x28, x29, [sp, #224]
    mrs   x1, elr_el1
    stp   x30, x1, [sp, #240]
    mrs   x1, spsr_el1
    str   x1, [sp, #256]

    mov   x1, sp
    bl    {handler}

    ldr   x1, [sp, #256]
    msr   spsr_el1, x1
    ldp   x30, x1, [sp, #240]
    msr   elr_el1, x1
    ldp   x28, x29, [sp, #224]
    ldp   x26, x27, [sp, #208]
    ldp   x24, x25, [sp, #192]
    ldp   x22, x23, [sp, #176]
    ldp   x20, x21, [sp, #160]
    ldp   x18, x19, [sp, #144]
    ldp   x16, x17, [sp, #128]
    ldp   x14, x15, [sp, #112]
    ldp   x12, x13, [sp, #96]
    ldp   x10, x11, [sp, #80]
    ldp   x8, x9, [sp, #64]
    ldp   x6, x7, [sp, #48]
    ldp   x4, x5, [sp, #32]
    ldp   x2, x3, [sp, #16]
    ldp   x0, x1, [sp, #0]
    add   sp, sp, #{frame}
    eret
"#,
    frame = const FRAME_SIZE,
    handler = sym handle_exception,
);

unsafe extern "C" {
    static exception_vectors: [u8; 2048];
}

pub type Report = fn(&ExceptionInfo) -> !;

static REPORT: AtomicPtr<()> = AtomicPtr::new(ptr::null_mut());

pub fn init(report: Report) {
    REPORT.store(report as *mut (), Ordering::Release);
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
    pub kind: &'static str,
    pub origin: &'static str,
    pub esr: u64,
    pub elr: u64,
    pub far: u64,
    pub spsr: u64,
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

    let report = REPORT.load(Ordering::Acquire);
    if report.is_null() {
        halt_loop();
    }
    let report: Report = unsafe { core::mem::transmute::<*mut (), Report>(report) };
    report(&info)
}
