# Investigação: 001-liga-na-maquina-virtual

> Data: 2026-11-30. Tudo abaixo foi medido nesta máquina (Ubuntu 24.04 do Vaio, sem `/dev/kvm`), salvo indicação.

## Medido na máquina virtual

| Pergunta | Resultado | Confidência |
|----------|-----------|-------------|
| O `screendump` do QEMU 10.2.1 grava PNG direto? | Sim: `{"execute":"screendump","arguments":{"filename":"tela.png","format":"png"}}` gravou «PNG image data, 1280 x 800, 8-bit/color RGB». Sem `format`, grava PPM (P6). | 🟢 |
| Qual a resolução padrão do vídeo do OVMF 4M? | 1280×800, com a placa de vídeo padrão da máquina `q35`. | 🟢 |
| Pasta como disco FAT somente de leitura funciona? | No disco IDE padrão, não: o QEMU sai com «Block node is read-only». Com `-drive if=none,id=esp,format=raw,file=fat:<pasta>,readonly=on -device virtio-blk-pci,drive=esp`, sim; o OVMF lista o disco como «UEFI Misc Device». | 🟢 |
| A saída de texto do firmware chega à porta serial? | Sim: as linhas «BdsDxe: …» e o menu de boot apareceram na serial, com sequências de controle (ESC [ …) no meio. Confirma o EC-03 da bancada: a marca precisa ser procurada dentro da linha. | 🟢 |
| O QMP em soquete local responde? | Sim: saudação, `qmp_capabilities`, `screendump` e `quit` devolveram `{"return": {}}`; o QEMU saiu com código 0. | 🟢 |
| Com variáveis de firmware novas e partição EFI vazia, o que o OVMF faz? | Abre o menu «Please select boot device». Com `EFI/BOOT/BOOTX64.EFI` presente, o esperado é o boot direto; a confirmar na primeira execução da bancada. | 🟡 |

## Consultado

| Item | Resultado | Confidência |
|------|-----------|-------------|
| Biblioteca `uefi` | Versão 0.41.0, licença MIT ou Apache-2.0, exige Rust 1.91 (instalado: 1.100.1). Recursos opcionais desligados por padrão (`alloc`, `global_allocator`, `panic_handler`, `logger`); o carregador não os usa. | 🟢 |
| Biblioteca `png` | Versão 0.18.1, MIT ou Apache-2.0. | 🟢 |
| Biblioteca `ctrlc` | Versão 3.5.3, MIT ou Apache-2.0; o recurso `termination` cobre SIGTERM e SIGHUP. | 🟢 |
| Alvos instalados | `x86_64-unknown-uefi`, `x86_64-unknown-none` e o do computador de desenvolvimento. | 🟢 |

## Alternativas avaliadas

1. **Ligações próprias para o UEFI, sem biblioteca.** Possível (as tabelas são públicas), mas a decisão 0009 e a especificação já preveem a biblioteca atrás de fronteira. Fica como caminho de saída: trocar só `firmware.rs`.
2. **Núcleo relocável ou na metade alta da memória.** Mais robusto contra endereço ocupado, mas exige relocação ou tabelas de páginas próprias, que são gerência de memória além do mínimo (não-objetivo do PRD). Registrado como correção possível da premissa P-02.
3. **Foto em PPM.** Dispensaria o decodificador de PNG, mas a referência versionada teria 3 MB. Descartado.
4. **Imagem de disco FAT gerada.** Exigiria ferramenta externa ou código de sistema de arquivos; a pasta resolve.

## A medir durante a implementação

- Tempo do OVMF até lançar o carregador, por emulação (entra no orçamento de 20 s da bancada).
- Se 0x200000 está livre no mapa de memória do OVMF (a reserva do carregador responde).
- Formato de pixel entregue pelo OVMF (esperado: `Bgr8`).
