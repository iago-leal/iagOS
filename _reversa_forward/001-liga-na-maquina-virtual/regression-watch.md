# Vigia de regressão: 001-liga-na-maquina-virtual

Feature greenfield: ainda não houve extração de código, portanto não há regras 🟢 para vigiar. A tabela principal fica vazia.

## Itens vigiados

| ID | Origem (arquivo, seção) | Regra esperada após mudança | Tipo de verificação | Sinal de violação |
|---|---|---|---|---|

## Observações

Sem peso de regressão. São os requisitos 🟡 implementados nesta feature (de `requirements.md`, seção 5, com origem nas specs de `_reversa_sdd/sdd/`). Ganham peso quando uma extração `/reversa` sobre o código novo os confirmar como 🟢.

| ID | Requisito | Onde está no código | Como se confere hoje |
|---|---|---|---|
| O001 | RF-01: layout fixo da passagem, com assinatura `IAGOSBOO`, versão 1 e tamanho | `passagem/src/lib.rs` | `cargo test -p passagem` |
| O002 | RF-02: o núcleo valida a passagem e emite `passagem-invalida` | `passagem/src/lib.rs`, `nucleo/src/inicio.rs` | Testes unitários dos dois pacotes |
| O003 | RF-03: tabela única de tradução dos tipos de memória; a passagem fica em região `Carregador` | `carregador/src/memoria.rs` | `cargo test -p carregador` |
| O004 | RF-04: `iagos.efi` anuncia `IAGOS:CARREGADOR:INICIO` com a versão | `carregador/src/main.rs` | Diário de `cargo bancada ligar` |
| O005 | RF-05: localizar, validar e copiar `nucleo.elf` | `carregador/src/elf.rs`, `caminho.rs`, `firmware.rs` | Testes do leitor de ELF e o boot na bancada |
| O006 | RF-06: quadro de vídeo `Rgb8` ou `Bgr8`, fundo pintado antes da saída | `carregador/src/video.rs` | Foto do modo `trava` em `testar-falhas` |
| O007 | RF-07: pilha de 64 KiB, saída dos serviços de boot em até 3 tentativas, salto `sysv64` | `carregador/src/main.rs`, `firmware.rs` | Linha `IAGOS:CARREGADOR:SAIDA` no diário |
| O008 | RF-08: falha antes da saída escreve `IAGOS:BOOT:FALHA:<motivo>` e devolve o controle | `carregador/src/main.rs` | Modo `sem-nucleo` em `testar-falhas` |
| O009 | RF-09: núcleo `no_std`, COM1 a 115200 8N1, três linhas de início | `nucleo/src/serial.rs`, `inicio.rs` | Diário de `cargo bancada ligar` |
| O010 | RF-10: fundo, «iagOS» centralizado, fonte 8×16 a 4×, dois formatos de pixel | `nucleo/src/tela.rs`, `fonte.rs`, `texto.rs` | Comparação com `bancada/referencia/tela-1280x800.png` |
| O011 | RF-11: `IAGOS:BOOT:OK` é a última linha e ocorre uma vez no código do núcleo | `nucleo/src/inicio.rs` | `grep -rn 'IAGOS:BOOT:OK' nucleo/src` e o diário |
| O012 | RF-12: tratador de pânico escreve `IAGOS:BOOT:FALHA:panico` na serial e na tela | `nucleo/src/main.rs`, `inicio.rs` | Modo `panico` em `testar-falhas` |
| O013 | RF-13: modos de quebra `panico` e `trava` só na compilação que os pede | `nucleo/Cargo.toml`, `nucleo/src/main.rs` | `testar-falhas`; a compilação normal não tem as features |
| O014 | RF-14: `cargo bancada <subcomando>`, conferência do ambiente e compilação, código 3 nos erros | `bancada/src/main.rs`, `ambiente.rs`, `compilacao.rs` | `cargo bancada --help`; testes unitários |
| O015 | RF-15: partição EFI somente de leitura, QEMU sem janela, 256 MiB, variáveis novas, sem rede | `bancada/src/esp.rs`, `qemu.rs` | `cargo bancada ligar`; campo `aceleracao` do veredito |
| O016 | RF-16: decisão pela primeira condição (sucesso, falha ou 20 s) | `bancada/src/diario.rs`, `ciclo.rs` | Os três modos de `testar-falhas` |
| O017 | RF-17: foto em toda execução e comparação com a referência no sucesso | `bancada/src/qmp.rs`, `imagem.rs`, `ciclo.rs` | Trocar a cor de fundo dá `tela-diferente` |
| O018 | RF-18: encerrar a máquina virtual, matando em 2 s se preciso, inclusive na interrupção | `bancada/src/qemu.rs`, `sinais.rs` | Dez execuções seguidas sem processo sobrando |
| O019 | RF-19: `diario.txt`, `tela.png`, `veredito.json`, atalho `ultima`, linha `VEREDITO:` e códigos 0 a 3 | `bancada/src/veredito.rs`, `json.rs`, `ciclo.rs` | Pasta `target/bancada/ultima/` |
| O020 | RF-20: `testar-falhas` só passa com os três vereditos esperados | `bancada/src/falhas.rs` | `cargo bancada testar-falhas` |
| O021 | RF-21: `referencia` só grava depois da confirmação `GRAVAR` | `bancada/src/referencia.rs` | Resposta diferente deixa o arquivo igual |

## Histórico de re-extrações

Vazio. Será preenchido quando o `/reversa` rodar sobre o código novo.

## Arquivadas

Vazia.
