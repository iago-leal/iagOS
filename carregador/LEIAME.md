# carregador

O carregador do iagOS: um aplicativo UEFI (`iagos.efi`) que lê `nucleo.elf` da pasta de onde foi
lançado, copia o núcleo para a memória, obtém o quadro de vídeo, sai dos serviços de boot e salta
para o núcleo com a `PassagemDeBoot`.

A biblioteca `uefi` só aparece em `src/firmware.rs` (decisão 0009); o resto do pacote fala com o
firmware pelas interfaces próprias desse módulo.

Especificação: `_reversa_sdd/sdd/carregador-uefi.md`.

Testes: `cargo test -p carregador`. Para rodar de verdade: `cargo bancada ligar`.
