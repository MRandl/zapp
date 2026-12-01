ENTRY(_start)
INCLUDE board.ld

__kernel_text_offset = __kernel_load_addr - ORIGIN(RAM);
__kernel_image_size = ABSOLUTE(__kernel_end - __kernel_load_addr);

SECTIONS {
  .text __kernel_load_addr : { KEEP(*(.text._start)) *(.text*) } > RAM
  .rodata : { *(.rodata*) } > RAM
  .data   : { *(.data*) } > RAM
  .bss (NOLOAD) : ALIGN(16) {
    __bss_start = .;
    *(.bss*) *(COMMON)
    . = ALIGN(16);
    __bss_end = .;
  } > RAM
  .stack (NOLOAD) : ALIGN(16) {
    . += 64K;
    __stack_top = .;
  } > RAM
  __kernel_end = .;
}
