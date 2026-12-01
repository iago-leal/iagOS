# Delta de dados: 002-instalacao-no-vaio

A feature não tem banco de dados. O que muda são arquivos: dois na partição EFI e quatro de texto por pasta de resultados.

## Na partição EFI (ou na pasta de ensaio)

| Caminho | Origem | Observação |
|---------|--------|------------|
| `EFI/iagOS/iagos.efi` | `target/x86_64-unknown-uefi/release/iagos.efi` | Carregador que acabou de ligar na máquina virtual. |
| `EFI/iagOS/nucleo.elf` | `target/x86_64-unknown-none/release/nucleo` | Núcleo; o carregador o procura na própria pasta. |

Nada mais é criado, alterado ou apagado na partição. `vaio remover` apaga os arquivos de `EFI/iagOS` e a pasta.

## Na pasta de resultados

Real: `target/bancada/vaio/`. Ensaio: `target/bancada/vaio-ensaio/`. As duas ficam fora do Git (`target/`).

| Arquivo | Quem grava | Conteúdo |
|---------|------------|----------|
| `investigacao.txt` | `vaio investigar` | Disco, partição, espaço livre, firmware, Secure Boot, se `EFI/iagOS` existe, arquivos com SHA-256 e NVRAM. |
| `antes.txt` | `vaio instalar` e `vaio remover`, depois da confirmação e antes da primeira gravação | Fotografia da partição e da NVRAM. |
| `depois.txt` | os mesmos, depois da gravação | Fotografia e resultado da comparação. |
| `roteiro.txt` | `vaio instalar` | Passo a passo do teste real. |

## Formato da fotografia

Texto, uma entrada por linha, em ordem de caminho:

```
# iagOS: fotografia da partição EFI
# modo: real            (ou ENSAIO)
# momento: antes        (ou depois)
# data: 2026-11-30T23-10-00Z
# montagem: /boot/efi

[fora de EFI/iagOS]
pasta    -        -                                                                 EFI/BOOT
arquivo  966664   <sha256 em hexadecimal>                                           EFI/BOOT/BOOTX64.EFI

[EFI/iagOS]
arquivo  28160    <sha256>                                                          EFI/iagOS/iagos.efi

[nvram]
BootCurrent: 0000
...
```

## Estruturas novas no código

| Estrutura | Módulo | Papel |
|-----------|--------|-------|
| `Entrada { caminho, tipo, tamanho, sha256 }` | `vaio/fotografia.rs` | Um arquivo, pasta ou atalho da partição. |
| `Fotografia { fora, dentro, nvram }` | `vaio/fotografia.rs` | Estado da partição e da NVRAM num instante. |
| `Diferenca` | `vaio/fotografia.rs` | Alterado, criado, apagado ou NVRAM alterada. |
| `Particao`, `Disco` | `vaio/mod.rs` | Identidade lida da máquina. |
| `Maquina` (interface) | `vaio/mod.rs` | O que os fluxos pedem à máquina: identidade, NVRAM, firmware e as gravações. |
