MEMORY
{
    ROM  (rx)  : ORIGIN = 0x00020000, LENGTH = 64K
    RAM  (rwx) : ORIGIN = 0x00000000, LENGTH = 64K
}

SECTIONS
{
    .boot 0x00020000 :
    {
        KEEP(*(.boot))
    } > ROM

    .text :
    {
        *(.text .text.*)
    } > ROM

    .rodata :
    {
        *(.rodata .rodata.*)
    } > ROM

    .data :
    {
        *(.data .data.*)
    } > RAM

    .bss :
    {
        *(.bss .bss.*)
    } > RAM

    _stack_top = ORIGIN(RAM) + LENGTH(RAM);
}
