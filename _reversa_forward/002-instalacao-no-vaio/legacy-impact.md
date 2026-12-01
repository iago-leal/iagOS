# Impacto no legado: 002-instalacao-no-vaio

> Feature greenfield, sem legado pré-existente. Âncora: prd.md + specs SDD.

- **Data:** 2026-12-01
- **Feature:** `002-instalacao-no-vaio` (instalação no Vaio)
- **Política de edição no momento da execução:** `.reversa/reversa-config.json` com `allowLegacyEdits: true` e `allowedPaths: []` (lista vazia: nenhum caminho restrito).
- **Ações:** 19 de 19 concluídas.

## Arquivos afetados

| Arquivo afetado | Componente | Tipo | Severidade | Justificativa |
|---|---|---|---|---|
| `bancada/src/vaio/mod.rs`, `fotografia.rs`, `investigar.rs`, `instalar.rs`, `remover.rs`, `roteiro.rs`, `ensaio.rs`, `real.rs` | `instalacao-no-vaio` | `componente-novo` | HIGH | Subcomando `cargo bancada vaio`, que pode gravar na partição EFI interna. Só grava em `EFI/iagOS`, depois do quadro, da palavra digitada e da fotografia de antes, e com poder de administrador dado pelo criador. Nesta entrega nada foi gravado na partição real. |
| `bancada/src/vaio/apoio.rs` | `instalacao-no-vaio` | `componente-novo` | LOW | Só nos testes: pasta de ensaio preenchida e máquina dublê que erra de propósito. |
| `bancada/src/sistema.rs` | `bancada` | `componente-novo` | MEDIUM | Módulo de fronteira: único lugar que lança `findmnt`, `lsblk`, `efibootmgr -v`, `sudo`, `mkdir`, `cp`, `rm`, `rmdir` e `sync`, e que lê o `/sys`. Entrega o arquivo da senha ao `sudo` como entrada padrão, sem ler o conteúdo. |
| `bancada/src/sha256.rs` | `bancada` | `componente-novo` | LOW | SHA-256 próprio, conferido com os vetores do padrão e com o `sha256sum`. |
| `bancada/src/ciclo.rs` | `bancada` | `componente-novo` | LOW | O `Execucao` passa a expor os binários que o ciclo compilou e ligou. O comportamento de `ligar`, `testar-falhas` e `referencia` não muda. |
| `bancada/src/main.rs` | `bancada` | `componente-novo` | LOW | Aceita `vaio <ação>` com opções; a ajuda descreve o subcomando. Os outros subcomandos seguem iguais. |
| `bancada/LEIAME.md` | `bancada` | `componente-novo` | LOW | Parágrafo sobre `cargo bancada vaio` e a fronteira `sistema.rs`. |

Nenhum arquivo foi apagado. Os arquivos alterados foram criados pela feature 001 nesta mesma execução autônoma, e nenhum `Cargo.toml` mudou: não há biblioteca nova.

## Diff conceitual por componente

**instalacao-no-vaio.** Novo componente. `vaio investigar` só lê: a identidade do disco e da partição, o espaço livre, o firmware, o Secure Boot, a NVRAM e a lista de arquivos da partição com SHA-256, e grava `investigacao.txt`. `vaio instalar` liga o iagOS na máquina virtual e só segue se ele ligar. Em seguida confere a montagem, o UUID `4599-11D6`, o PTUUID `2356be1a-…` e os 2 MiB livres, mostra o quadro com os comandos exatos e pede `INSTALAR`. Então fotografa a partição e a NVRAM, copia os dois arquivos para `EFI/iagOS`, descarrega os dados para o disco, fotografa de novo, compara, confere os hashes e imprime o roteiro do teste. `vaio remover` faz o mesmo com `REMOVER`, apagando arquivo por arquivo. Em ensaio, uma pasta dentro de `target/` ou da pasta temporária faz o papel da partição, e não há poder de administrador.

**bancada.** Ganhou a fronteira com os programas do sistema e o SHA-256 próprio; o ciclo devolve os binários que ligaram, para a instalação copiar exatamente esses.

**carregador-uefi.** Sem mudança. A instalação depende de ele achar `nucleo.elf` na própria pasta, o que o teste `nucleo_fica_na_pasta_do_carregador` já cobre para `\EFI\iagOS\iagos.efi`.

## Preservadas

Vazia. Feature greenfield: não há regras extraídas de código anterior.

## Modificadas

Vazia. Feature greenfield: não há regras extraídas de código anterior.
