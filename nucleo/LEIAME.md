# nucleo

O núcleo mínimo do iagOS: um executável ELF de 64 bits, sem biblioteca padrão, carregado em
0x200000. Valida a passagem de boot, escreve o diário na porta serial COM1, pinta a tela e escreve
«iagOS» com fonte própria. A última linha do caminho feliz é `IAGOS:BOOT:OK`.

As features `quebra-panico` e `quebra-trava` existem só para a bancada provar que acusa falha; a
compilação normal não as contém.

Especificação: `_reversa_sdd/sdd/nucleo-minimo.md`.

Testes: `cargo test -p nucleo`. Para rodar de verdade: `cargo bancada ligar`.
