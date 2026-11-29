ENTRY(_start)
SECTIONS {
  . = 0x40080000;
  .text   : { KEEP(*(.text._start)) *(.text*) }
  .rodata : { *(.rodata*) }
  .data   : { *(.data*) }
  .bss (NOLOAD) : ALIGN(16) {
    __bss_start = .;
    *(.bss*) *(COMMON)
    . = ALIGN(16);
    __bss_end = .;
  }
  . = ALIGN(16);
  . += 64K;            /* boot stack */
  __stack_top = .;
}