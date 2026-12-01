/* Roteiro de ligação do núcleo do iagOS.
 *
 * O núcleo não é relocável: o carregador o copia para o endereço físico pedido aqui, e as
 * tabelas de páginas do firmware mapeiam esse endereço nele mesmo.
 */

ENTRY(_start)

PHDRS
{
    texto           PT_LOAD FLAGS(5); /* leitura e execução */
    somente_leitura PT_LOAD FLAGS(4); /* leitura */
    dados           PT_LOAD FLAGS(6); /* leitura e escrita */
}

SECTIONS
{
    . = 0x200000;

    .text : ALIGN(4096)
    {
        *(.text._start)
        *(.text .text.*)
    } :texto

    .rodata : ALIGN(4096)
    {
        *(.rodata .rodata.*)
    } :somente_leitura

    .data : ALIGN(4096)
    {
        *(.data .data.*)
        *(.got .got.*)
    } :dados

    .bss : ALIGN(4096)
    {
        *(.bss .bss.*)
        *(COMMON)
    } :dados

    /DISCARD/ :
    {
        *(.eh_frame*)
        *(.note*)
        *(.comment*)
    }
}
