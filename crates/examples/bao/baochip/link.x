/* Baochip-1x bare-metal image, laid out like xous-core's baremetal bao1x target:
   RRAM 0x6006_0000 is BAREMETAL_START; the first 0x400 bytes hold boot1's signature
   block (768 B) and statics (256 B). The image must be signed before boot1 will run it. */
MEMORY
{
  FLASH : ORIGIN = 0x60060400, LENGTH = 256K - 1K
  RAM   : ORIGIN = 0x61000000, LENGTH = 2048K
}

ENTRY(_start)

/* Keep a 16-byte gap below the end of RAM (xous reserves a DMA gutter there). */
_stack_top = ORIGIN(RAM) + LENGTH(RAM) - 16;

SECTIONS
{
  .text ORIGIN(FLASH) :
  {
    KEEP(*(.text.init));
    *(.text .text.*);
  } > FLASH

  .rodata : ALIGN(4)
  {
    *(.srodata .srodata.*);
    *(.rodata .rodata.*);
    . = ALIGN(4);
  } > FLASH

  .data : ALIGN(4)
  {
    _sidata = LOADADDR(.data);
    _sdata = .;
    PROVIDE(__global_pointer$ = . + 0x800);
    *(.sdata .sdata.* .data .data.*);
    . = ALIGN(4);
    _edata = .;
  } > RAM AT > FLASH

  .bss (NOLOAD) : ALIGN(4)
  {
    _sbss = .;
    *(.sbss .sbss.* .bss .bss.* COMMON);
    . = ALIGN(4);
    _ebss = .;
  } > RAM

  /DISCARD/ : { *(.eh_frame .eh_frame_hdr) }
}
