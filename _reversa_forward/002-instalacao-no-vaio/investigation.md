# Investigação: 002-instalacao-no-vaio

> Data: 2026-11-30. Tudo abaixo foi medido nesta máquina (Ubuntu interno do Vaio), só com leitura. Nada foi gravado na partição EFI nem na NVRAM.

## Medido na partição EFI e no disco

| Pergunta | Resultado | Confidência |
|----------|-----------|-------------|
| Onde está montada a partição EFI? | `/boot/efi`, vfat, UUID `4599-11D6`, pelo `/etc/fstab` (por UUID). | 🟢 |
| Dá para ler sem poder de administrador? | Sim: `fmask=0022,dmask=0022`, dono root. Leitura livre, gravação só com `sudo`. | 🟢 |
| Como a ferramenta acha a partição? | `findmnt -P -b -o SOURCE,UUID,FSTYPE,AVAIL,SIZE --mountpoint /boot/efi` devolve `SOURCE="/dev/sda1" UUID="4599-11D6" FSTYPE="vfat" AVAIL="1118556160" SIZE="1124995072"`, código 0. Sem montagem, saída vazia e código 1. | 🟢 |
| Como chega ao disco? | `lsblk -P -b -n -o NAME,PKNAME,UUID,PARTUUID,FSTYPE,SIZE <partição>` dá `PKNAME="sda"`; `lsblk -P -b -d -n -o NAME,PTUUID,MODEL,SIZE,TRAN /dev/sda` dá `PTUUID="2356be1a-4d26-468a-ab46-af771cd19f2e" MODEL="KINGSTON SA400S37480G" SIZE="480103981056" TRAN="sata"`. | 🟢 |
| Quanto espaço livre há? | 1 118 556 160 bytes de 1 124 995 072. Os dois arquivos do iagOS somam cerca de 50 KiB. | 🟢 |
| O que há na partição? | 8 arquivos, cerca de 6 MiB, em `EFI/BOOT` e `EFI/ubuntu`. `EFI/iagOS` não existe. | 🟢 |
| Quanto tempo leva a fotografia? | A medir com o código pronto; o `sha256sum` dos 8 arquivos leva menos de 1 s. | 🟡 |

## Medido na NVRAM e no firmware

| Pergunta | Resultado | Confidência |
|----------|-----------|-------------|
| O `efibootmgr -v` lista sem poder de administrador? | Sim, código 0. | 🟢 |
| O que a NVRAM traz hoje? | `BootCurrent: 0000`, `Timeout: 0 seconds`, `BootOrder: 0000,2001,2002,2003`, `Boot0000* Ubuntu` (`\EFI\ubuntu\grubx64.efi` na partição `20faad97-…`), `Boot2001* EFI USB Device`, `Boot2002* EFI DVD/CDROM`, `Boot2003* EFI Network`. | 🟢 |
| Firmware | `SVF14N13CXB`, BIOS `R0220DD`, de `10/28/2013` (`/sys/class/dmi/id/`). | 🟢 |
| Secure Boot | Desabilitado: o quinto byte de `SecureBoot-8be4df61-…` em `/sys/firmware/efi/efivars/` vale 0. | 🟢 |
| Há autorização de administrador aberta nesta sessão? | Não: `sudo -n true` responde «uma senha é necessária», código 1. | 🟢 |

Observação: as notas do usuário, de 2026-10-05, registram `BootOrder 2001,0000,2002,2003`. Hoje a ordem lida é `0000,2001,2002,2003`. A diferença só é relatada; a ferramenta não mexe na NVRAM.

## Medido no GRUB instalado

| Pergunta | Resultado | Confidência |
|----------|-----------|-------------|
| Qual GRUB está na partição? | `EFI/ubuntu/grubx64.efi`, SHA-256 `a831af01…965c`, idêntico ao `/usr/lib/grub/x86_64-efi-signed/grubx64.efi.signed`: o monolítico assinado do Ubuntu. | 🟢 |
| Ele tem o comando `chainloader`? | Sim: o binário traz `chainloader`, `search.fs_uuid` e `configfile` embutidos. | 🟢 |
| Como o GRUB aparece no boot? | `GRUB_TIMEOUT_STYLE=hidden`, `GRUB_TIMEOUT=0`. As notas do usuário dizem que Esc no boot abre o menu. | 🟡 |
| O `chainloader` lança um aplicativo UEFI sem assinatura? | Com o Secure Boot desabilitado, espera-se que sim. Só o teste real prova. | 🟡 |

## Consultado

| Item | Resultado | Confidência |
|------|-----------|-------------|
| Como o carregador acha o núcleo | `carregador/src/caminho.rs` troca o nome do próprio arquivo por `nucleo.elf`; o teste `nucleo_fica_na_pasta_do_carregador` cobre `\EFI\iagOS\iagos.efi`. Basta copiar os dois arquivos para a mesma pasta. | 🟢 |
| Binários que a bancada compila | `target/x86_64-unknown-uefi/release/iagos.efi` (28 160 bytes) e `target/x86_64-unknown-none/release/nucleo` (21 432 bytes), copiado como `nucleo.elf`. | 🟢 |
| Confirmação digitada existente | `bancada/src/referencia.rs`: palavra exata, lida da entrada padrão; funciona por pipe, sem terminal. | 🟢 |
| Tela do Vaio | 1920×1080. O núcleo centraliza e amplia o texto conforme a resolução recebida. | 🟡 |

## Alternativas avaliadas

1. **Console do GRUB com `chainloader` (adotada, premissa P-01).** Não grava nada fora de `\EFI\iagOS\` nem na NVRAM. Custa digitar três linhas no teclado do próprio notebook a cada teste.
2. **Entrada «iagOS» no menu do GRUB** (`/etc/grub.d/40_custom` e `update-grub`). Mais cômoda, mas grava em `/boot/grub/grub.cfg`, fora do escopo (NG-01), e pede autorização expressa.
3. **Registro na NVRAM** (`efibootmgr -c`). Proibido pelas regras do usuário e pela decisão 0008.
4. **Menu de boot do firmware Sony** (ASSIST ou F11). Não lista arquivos avulsos da partição: só entradas da NVRAM e mídias removíveis. Não serve sem a alternativa 3.
5. **Substituir `\EFI\BOOT\BOOTX64.EFI`.** Descartada: fere a RN-01.

## A medir durante a implementação

- Tempo da fotografia completa da partição real (meta: até 10 s).
- Se `sync -f` sobre um arquivo de `/boot/efi` funciona sem poder de administrador. No ensaio, o mesmo comando roda sobre a pasta de ensaio.
- A medir só no teste real, pelo criador: se o Esc abre o GRUB, se o `chainloader` lança o iagOS, se o endereço 0x200000 está livre e se o nome aparece na tela.
