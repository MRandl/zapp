.section .text._start
.global _start
_start:
    b     entry
    .word 0
    .quad __kernel_text_offset
    .quad __kernel_image_size
    .quad 0
    .quad 0
    .quad 0
    .quad 0
    .ascii "ARM\x64"
    .word 0

entry:
    adr   x1, _start
    ldr   x2, =_start
    cmp   x1, x2
    b.ne  park

    // are we on cpu0?
    mrs   x1, mpidr_el1  // read processor affinity
    and   x1, x1, #0xff  // only keep the part where it says the core number
    cbnz  x1, park       // if not core zero, go to sleep

    // what exception level?
    mrs   x1, CurrentEL
    ubfx  x1, x1, #2, #2
    cmp   x1, #1          // level 1 goes to its code
    b.eq  in_el1
    cmp   x1, #2          // level 2 as well
    b.eq  in_el2
    b     park            // booting at level 3 not supported here

in_el2:
    // set some values for el1 from el2 level
    mov   x2, #(1 << 31)        // enable EL1 running 64-bit instead of 32
    msr   hcr_el2, x2
    mov   x2, #3                // let EL1 use the physical timer/counter
    msr   cnthctl_el2, x2
    msr   cntvoff_el2, xzr      // no offset for virtual counter
    mov   x2, #0x3c5            // some settings for el1: interrupts all masked, and el1 has its
    msr   spsr_el2, x2          // own stack pointer, and the next eret should go to el1

    // now ready to switch to el1
    adr   x2, in_el1            
    msr   elr_el2, x2
    eret

in_el1:
    // the stack is at __stack_top and grows down
    ldr   x1, =__stack_top
    mov   sp, x1

    // zero out the zero area .bss
    ldr   x1, =__bss_start
    ldr   x2, =__bss_end
1:  cmp   x1, x2
    b.hs  2f
    str   xzr, [x1], #8
    b     1b

    // hand to rust code
2:  bl    kmain                 // x0 = DTB pointer on Pi, or whatever the bootloader decided


park:
    wfe
    b     park
