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
    msr   daifset, #0xf         // no interrupts or exceptions of any kind while we set things up
    mov   x19, x0               // keep the DTB pointer somewhere safe, x0 gets reused below

    // are we on cpu0?
    mrs   x1, mpidr_el1  // read processor affinity
    ubfx  x2, x1, #32, #8       // grab the top cluster number
    and   x1, x1, #0xffffff     // grab the core number and the two lower cluster numbers
    orr   x1, x1, x2            // all of them must be zero for this to be the very first core
    cbnz  x1, park       // if not core zero, go to sleep

    // what exception level?
    mrs   x1, CurrentEL
    ubfx  x1, x1, #2, #2
    cmp   x1, #1          // level 1 goes to its code
    b.eq  in_el1
    cmp   x1, #2          // level 2 as well
    b.eq  in_el2
    b     park            // booting at level 3, or god forbid, at level 0, not supported here

in_el2:
    // put el2 itself in a known state: mmu and caches off, little-endian
    mov   x2, #0x0830
    movk  x2, #0x30c5, lsl #16
    msr   sctlr_el2, x2
    isb                         // make sure the change is applied before going on

    // set some values for el1 from el2 level
    mov   x2, #(1 << 31)        // enable EL1 running 64-bit instead of 32
    msr   hcr_el2, x2           // everything else off: el2 shouldn't be frequently called
    isb
    mov   x2, #3                // let EL1 use the physical timer/counter
    msr   cnthctl_el2, x2
    msr   cntvoff_el2, xzr      // no offset for virtual counter

    mov   x2, #0x33ff           // let el1 use floating point and simd without escalating to el2,
    msr   cptr_el2, x2          // but sve and sme still get blocked since we don't use them
    msr   hstr_el2, xzr         // don't catch any of el1's old 32-bit style register accesses
    msr   vttbr_el2, xzr        // no second layer of address translation for el1

    // el1 sees these two instead of the real cpu id registers, so copy the real values in
    mrs   x2, midr_el1
    msr   vpidr_el2, x2
    mrs   x2, mpidr_el1
    msr   vmpidr_el2, x2

    // give el1 all the performance counters and don't escalate its debug operations
    mov   x2, xzr               // zero counters for el1 if there is no pmu
    mrs   x3, id_aa64dfr0_el1
    ubfx  x3, x3, #8, #4        // which pmu version does this cpu have?
    cbz   x3, .Lset_mdcr        // 0 means no pmu at all
    cmp   x3, #0xf              // 0xf means a vendor-specific one, leave it alone
    b.eq  .Lset_mdcr
    mrs   x2, pmcr_el0
    ubfx  x2, x2, #11, #5       // how many counters there are, hand them all to el1
.Lset_mdcr:
    msr   mdcr_el2, x2

    // if the cpu talks to a gicv3 through registers, unlock those registers for el1
    mrs   x3, id_aa64pfr0_el1
    ubfx  x3, x3, #24, #4       // does the cpu have the gicv3 register interface?
    cbz   x3, .Lgic_done        // no, nothing to unlock
    mrs   x2, S3_4_C12_C9_5     // icc_sre_el2
    orr   x2, x2, #1            // use the registers instead of the old memory-mapped way
    orr   x2, x2, #8            // and let el1 use them too
    msr   S3_4_C12_C9_5, x2
    isb
    msr   S3_4_C12_C11_0, xzr   // ich_hcr_el2: virtual interrupt stuff off, we don't use it
.Lgic_done:

    // el1's mmu could be left on with garbage after reset, turn it off before landing there
    mov   x2, #0x0800
    movk  x2, #0x30d0, lsl #16
    msr   sctlr_el1, x2

    mov   x2, #0x3c5            // some settings for el1: interrupts all masked, and el1 has its
    msr   spsr_el2, x2          // own stack pointer, and the next eret should go to el1

    // now ready to switch to el1
    adr   x2, in_el1
    msr   elr_el2, x2
    eret

in_el1:
    // put el1 in a known state: mmu, caches and alignment checks off, little-endian
    mov   x2, #0x0800
    movk  x2, #0x30d0, lsl #16
    msr   sctlr_el1, x2
    msr   cpacr_el1, xzr        // block floating point and simd, the kernel shouldn't use them
    msr   spsel, #1             // use el1's own stack pointer, not the one meant for el0
    isb                         // make sure all of this is applied before touching memory

    // were we loaded at the address we were linked for? if not, nothing will work, give up
    adr   x1, _start            // where we actually are
    ldr   x2, =_start           // where we should be
    cmp   x1, x2
    b.ne  park

    // the firmware might have left stale information as dirty cache lines
    // throw it away, or it could get a writeback later and overwrite our memory
    ldr   x1, =__bss_start
    ldr   x2, =__kernel_end
    mrs   x3, ctr_el0
    ubfx  x3, x3, #16, #4       // size of a cache line, as a power of two in 4-byte words
    mov   x4, #4
    lsl   x4, x4, x3            // now in bytes
    sub   x3, x4, #1
    bic   x1, x1, x3            // round the start down to a cache line
1:  dc    ivac, x1              // throw away this cache line, without writing it to memory
    add   x1, x1, x4
    cmp   x1, x2
    b.lo  1b
    dsb   sy                    // wait until all of that is actually done

    // the stack is at __stack_top and grows down
    ldr   x1, =__stack_top
    mov   sp, x1

    // zero out the zero area .bss
    ldr   x1, =__bss_start
    ldr   x2, =__bss_end
1:  cmp   x1, x2
    b.hs  2f
    stp   xzr, xzr, [x1], #16   // 16 bytes of zeros at a time
    b     1b

    // hand to rust code
2:  mov   x0, x19               // get the DTB pointer back
    bl    kmain                 // kernel gets to run kmain with a clean setup and a pointer to the DTB

park:
    wfe
    b     park
