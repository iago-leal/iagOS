# Impacto no legado: 001-liga-na-maquina-virtual

> Feature greenfield, sem legado pré-existente. Âncora: prd.md + specs SDD.

- **Data:** 2026-11-30
- **Feature:** `001-liga-na-maquina-virtual` (o iagOS liga na máquina virtual)
- **Política de edição no momento da execução:** `.reversa/reversa-config.json` com `allowLegacyEdits: true` e `allowedPaths: []` (lista vazia: nenhum caminho restrito).
- **Ações:** 26 de 26 concluídas.

## Arquivos afetados

| Arquivo afetado | Componente | Tipo | Severidade | Justificativa |
|---|---|---|---|---|
| `Cargo.toml`, `Cargo.lock`, `.cargo/config.toml` | Estrutura do projeto (as quatro specs) | `componente-novo` | LOW | Workspace com os quatro pacotes, o atalho `cargo bancada` e o modelo de relocação do núcleo. |
| `passagem/Cargo.toml`, `passagem/src/lib.rs`, `passagem/LEIAME.md` | `passagem-de-boot` | `componente-novo` | LOW | Contrato entre carregador e núcleo, só com `core`. |
| `carregador/Cargo.toml`, `carregador/src/main.rs`, `lib.rs`, `firmware.rs`, `elf.rs`, `memoria.rs`, `video.rs`, `serial.rs`, `caminho.rs`, `carregador/LEIAME.md` | `carregador-uefi` | `componente-novo` | LOW | Aplicativo UEFI `iagos.efi`; a biblioteca `uefi` fica só em `firmware.rs`. |
| `nucleo/Cargo.toml`, `nucleo/build.rs`, `nucleo/ligacao.ld`, `nucleo/src/main.rs`, `lib.rs`, `inicio.rs`, `serial.rs`, `tela.rs`, `fonte.rs`, `texto.rs`, `nucleo/LEIAME.md` | `nucleo-minimo` | `componente-novo` | LOW | Núcleo `no_std` carregado em 0x200000, com fonte própria. |
| `bancada/Cargo.toml`, `bancada/src/main.rs`, `ambiente.rs`, `compilacao.rs`, `esp.rs`, `qemu.rs`, `qmp.rs`, `diario.rs`, `imagem.rs`, `sinais.rs`, `veredito.rs`, `json.rs`, `ciclo.rs`, `falhas.rs`, `referencia.rs`, `bancada/LEIAME.md` | `bancada` | `componente-novo` | LOW | Ferramenta que liga o iagOS na máquina virtual e dá o veredito. |
| `bancada/referencia/tela-1280x800.png` | `bancada` | `componente-novo` | MEDIUM | Imagem de referência gravada pelo agente; a conferência pelo criador está pendente. |
| `.gitignore` | Estrutura do projeto | `componente-novo` | LOW | Único arquivo pré-existente alterado: três linhas acrescentadas, para ignorar `target/`. |

Nenhum arquivo pré-existente foi apagado.

## Diff conceitual por componente

**Estrutura do projeto.** O repositório, que só tinha documentos, passou a ser um workspace do Cargo com quatro pacotes. O atalho `cargo bancada` roda a ferramenta de teste; a pasta `target/` é ignorada pelo git.

**passagem-de-boot.** Existe agora a `PassagemDeBoot`, de 72 bytes, com assinatura `IAGOSBOO`, versão 1 e tamanho, o quadro de vídeo, o mapa de memória com os tipos do iagOS e a pilha do núcleo. O núcleo a valida antes de usar.

**carregador-uefi.** O firmware lança `iagos.efi`, que anuncia a versão, lê `nucleo.elf` da própria pasta, valida o ELF com leitor próprio, copia os segmentos para 0x200000, pinta o fundo, reserva 64 KiB de pilha, sai dos serviços de boot e salta para o núcleo. Em falha antes da saída, escreve `IAGOS:BOOT:FALHA:<motivo>`, espera 10 s e devolve o controle ao firmware.

**nucleo-minimo.** O núcleo valida a passagem, escreve o diário na COM1, pinta a tela, escreve «iagOS» centralizado com fonte de 8×16 ampliada 4 vezes e termina com `IAGOS:BOOT:OK`. O tratador de pânico escreve a marca de falha na serial e a mensagem na tela. Os modos de quebra `panico` e `trava` só existem quando pedidos na compilação.

**bancada.** `cargo bancada ligar` compila, monta a partição EFI numa pasta, liga o QEMU sem janela, acompanha o diário, fotografa a tela, compara com a referência, encerra a máquina e grava `diario.txt`, `tela.png`, `veredito.json` e `compilacao.txt`. `testar-falhas` prova que três falhas conhecidas são acusadas. `referencia` grava a imagem de referência depois de confirmação digitada.

## Preservadas

Vazia. Feature greenfield: não há regras extraídas de código anterior.

## Modificadas

Vazia. Feature greenfield: não há regras extraídas de código anterior.
