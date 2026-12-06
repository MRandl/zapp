use core::{
    arch::{asm, global_asm},
    sync::atomic::{AtomicBool, Ordering},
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

pub fn init() {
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
    kprintln!(
        "EXCEPTION: unhandled {} from {}",
        KINDS[index % 4],
        ORIGINS[index / 4]
    );
    kprintln!("  esr  {esr:#018x} (ec {:#04x})", esr >> 26);
    kprintln!("  elr  {elr:#018x}");
    kprintln!("  far  {far:#018x}");
    kprintln!("  spsr {spsr:#018x}");
    halt_loop()
}
