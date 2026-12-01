# Delta de dados: 001-liga-na-maquina-virtual

Projeto novo: tudo abaixo é criação. Não há migração.

## Estruturas novas na memória (pacote `passagem`)

Layout `repr(C)`, campos de largura fixa, x86_64 little-endian.

| Estrutura | Campo | Tipo | Observação |
|-----------|-------|------|------------|
| `PassagemDeBoot` (72 bytes) | `assinatura` | `[u8; 8]` | `IAGOSBOO` |
| | `versao` | `u32` | 1 |
| | `tamanho` | `u32` | `size_of::<PassagemDeBoot>()` |
| | `video` | `QuadroDeVideo` | |
| | `memoria_regioes` | `u64` | endereço físico da lista |
| | `memoria_quantidade` | `u64` | |
| | `pilha_inicio` | `u64` | endereço mais baixo |
| | `pilha_tamanho` | `u64` | 65536 |
| `QuadroDeVideo` (24 bytes) | `endereco` | `u64` | endereço físico do quadro |
| | `largura`, `altura`, `passo` | `u32` | em pixels |
| | `formato` | `u32` | 1 = `Rgb8`, 2 = `Bgr8` |
| `RegiaoDeMemoria` (24 bytes) | `inicio`, `tamanho` | `u64` | em bytes |
| | `tipo` | `u32` | 1 `Livre`, 2 `Reservada`, 3 `Carregador`, 4 `Nucleo`, 5 `PilhaNucleo`, 6 `Firmware`, 7 `Acpi`, 8 `Defeituosa` |
| | `reservado` | `u32` | zero |

Os tamanhos são conferidos por teste unitário.

## Arquivos novos gerados pela bancada

Em `target/bancada/<data-hora>-<pid>/` (fora do controle de versão):

| Arquivo | Conteúdo |
|---------|----------|
| `diario.txt` | Bytes da porta serial, como chegaram. |
| `tela.png` | Foto da tela pelo monitor. |
| `veredito.json` | `resultado`, `motivo`, `duracao_ms`, `boot_ms`, `aceleracao`, `modo_de_quebra`, `diario`, `tela`, `commit`. |

`target/bancada/ultima` é um atalho (link simbólico) para a pasta mais recente.

## Arquivo versionado novo

| Arquivo | Conteúdo |
|---------|----------|
| `bancada/referencia/tela-1280x800.png` | Foto de referência do boot correto. |

## Marcas do diário

`IAGOS:CARREGADOR:INICIO <versão>`, `IAGOS:CARREGADOR:VIDEO <l>x<a> <formato>`, `IAGOS:CARREGADOR:SAIDA <n> tentativa(s)`, `IAGOS:NUCLEO:INICIO`, `IAGOS:NUCLEO:VIDEO <l>x<a> <formato>`, `IAGOS:NUCLEO:MEMORIA <n> regioes <kib> KiB livres`, `IAGOS:NUCLEO:AVISO <texto>`, `IAGOS:BOOT:OK`, `IAGOS:BOOT:FALHA:<motivo>`.
