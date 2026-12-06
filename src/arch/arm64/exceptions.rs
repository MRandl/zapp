use core::{
    arch::{asm, global_asm},
    fmt, ptr,
    sync::atomic::{AtomicBool, AtomicPtr, Ordering},
};

use super::halt_loop;

global_asm!(
    r#"
.section .text.vectors, "ax"
.macro vector_entry index
    .balign 0x80
    mov   x0, #\index
    b     {handler}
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
"#,
    handler = sym unhandled_exception,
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

extern "C" fn unhandled_exception(index: u64) -> ! {
    static HANDLING: AtomicBool = AtomicBool::new(false);
    if HANDLING.swap(true, Ordering::Relaxed) {
        halt_loop();
    }

    let (esr, elr, far, spsr): (u64, u64, u64, u64);
    unsafe {
        asm!(
            "mrs {esr}, esr_el1",
            "mrs {elr}, elr_el1",
            "mrs {far}, far_el1",
            "mrs {spsr}, spsr_el1",
            esr = out(reg) esr,
            elr = out(reg) elr,
            far = out(reg) far,
            spsr = out(reg) spsr,
            options(nomem, nostack, preserves_flags),
        )
    };

    let index = index as usize & 0xf;
    let info = ExceptionInfo {
        kind: KINDS[index % 4],
        origin: ORIGINS[index / 4],
        esr,
        elr,
        far,
        spsr,
    };

    let report = REPORT.load(Ordering::Acquire);
    if report.is_null() {
        halt_loop();
    }
    let report: Report = unsafe { core::mem::transmute::<*mut (), Report>(report) };
    report(&info)
}
