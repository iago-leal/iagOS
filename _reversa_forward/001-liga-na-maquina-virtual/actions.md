# Actions: o iagOS liga na máquina virtual

> Identificador: `001-liga-na-maquina-virtual`
> Data: `2026-11-30`
> Roadmap: `_reversa_forward/001-liga-na-maquina-virtual/roadmap.md`

## Resumo

| Métrica | Valor |
|---------|-------|
| Total de ações | 26 |
| Paralelizáveis (`[//]`) | 13 |
| Maior cadeia de dependência | 9 (T001 → T003 → T004 → T008 → T013 → T019 → T020 → T021 → T023) |

## Fase 1, Preparação

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T001 | Criar o workspace do Cargo com os quatro pacotes, o apelido `cargo bancada`, as opções de ligação do núcleo e o perfil de compilação. | - | - | `Cargo.toml`, `.cargo/config.toml` | 🟡 | `[X]` |
| T002 | Acrescentar `target/` ao `.gitignore` (arquivo pré-existente; só acréscimo). | - | `[//]` | `.gitignore` | 🟢 | `[X]` |
| T003 | Criar o `Cargo.toml` de cada pacote e baixar as bibliotecas de terceiros `uefi`, `png` e `ctrlc` com `cargo fetch`, gerando o `Cargo.lock`. Esta ação autoriza o download. | T001 | - | `passagem/Cargo.toml`, `carregador/Cargo.toml`, `nucleo/Cargo.toml`, `bancada/Cargo.toml`, `Cargo.lock` | 🟢 | `[X]` |

## Fase 2, Testes

Os testes unitários ficam no mesmo arquivo do módulo que testam e são escritos na mesma ação (fase 3). Esta fase só prepara o que eles compartilham.

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T004 | Pacote `passagem`: estruturas `repr(C)`, construtor, validação, tipos de região e de formato, com testes de layout e de validação (PB RF-01 a RF-06). | T003 | - | `passagem/src/lib.rs` | 🟡 | `[X]` |

## Fase 3, Núcleo

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T005 | Núcleo: porta serial COM1 (115200 8N1, limite de 1000 tentativas por byte) e formatação de números sem alocação, com testes da formatação. | T003 | `[//]` | `nucleo/src/serial.rs`, `nucleo/src/texto.rs` | 🟡 | `[X]` |
| T006 | Núcleo: fonte própria, 95 glifos desenhados em grade de 5×7 e expandidos para 8×16 em tempo de compilação, com teste de cobertura (NM RF-05). | T003 | `[//]` | `nucleo/src/fonte.rs` | 🟡 | `[X]` |
| T007 | Núcleo: tela (pixel em `Rgb8` e `Bgr8` com passo de linha, preenchimento, texto ampliado e centralizado, caso de tela pequena), com testes (NM RF-04, RF-06, EC-02, EC-03). | T004, T006 | - | `nucleo/src/tela.rs` | 🟡 | `[X]` |
| T008 | Núcleo: entrada `_start`, sequência de início, marca de sucesso em ponto único, tratador de pânico com pânico duplo, modos de quebra, roteiro de ligação em 0x200000 (NM RF-01 a RF-03, RF-07 a RF-10). | T004, T005, T007 | - | `nucleo/src/main.rs`, `nucleo/src/lib.rs`, `nucleo/ligacao.ld`, `nucleo/build.rs` | 🟡 | `[X]` |
| T009 | Carregador: leitor e validador de ELF64, com testes para 32 bits, outra arquitetura, truncado e sem `PT_LOAD` (CU RF-04). | T003 | `[//]` | `carregador/src/elf.rs` | 🟡 | `[X]` |
| T010 | Carregador: tabela de tradução dos tipos de memória do UEFI e sobreposição das faixas do núcleo e da pilha, com testes (PB RF-07, RF-08). | T004 | `[//]` | `carregador/src/memoria.rs` | 🟡 | `[X]` |
| T011 | Carregador: pintura do fundo no quadro de vídeo e escrita direta na COM1. | T004 | `[//]` | `carregador/src/video.rs`, `carregador/src/serial.rs` | 🟡 | `[X]` |
| T012 | Carregador: módulo de fronteira com a biblioteca `uefi` (texto, leitura do `nucleo.elf` da própria pasta, reserva de páginas, GOP, espera, saída dos serviços de boot em até 3 tentativas). Ler antes o código-fonte da versão baixada. | T003, T010 | - | `carregador/src/firmware.rs` | 🟡 | `[X]` |
| T013 | Carregador: sequência principal, falhas com motivo e espera de 10 s, preenchimento da passagem, troca de pilha e salto (CU RF-01 a RF-03, RF-05 a RF-11). | T008, T009, T010, T011, T012 | - | `carregador/src/main.rs`, `carregador/src/lib.rs` | 🟡 | `[X]` |
| T014 | Bancada: conferência do ambiente e compilação dos dois alvos, com código 3 em falha (BA RF-02, RF-13, RF-14). | T003 | `[//]` | `bancada/src/ambiente.rs`, `bancada/src/compilacao.rs` | 🟡 | `[X]` |
| T015 | Bancada: montagem da pasta da partição EFI, processo do QEMU e cliente QMP (BA RF-03, RF-04, RF-08). | T003 | `[//]` | `bancada/src/esp.rs`, `bancada/src/qemu.rs`, `bancada/src/qmp.rs` | 🟢 | `[X]` |
| T016 | Bancada: leitura do diário e decisão (primeira marca, linhas completas, sequências de controle), com testes (BA RF-05, EC-01 a EC-03). | T003 | `[//]` | `bancada/src/diario.rs` | 🟡 | `[X]` |
| T017 | Bancada: módulo de fronteira da biblioteca `png` e comparação pixel a pixel, com testes (BA RF-06, EC-05). | T003 | `[//]` | `bancada/src/imagem.rs` | 🟢 | `[X]` |
| T018 | Bancada: módulo de fronteira dos sinais, `veredito.json`, data e hora em UTC e identificação do commit, com testes (BA RF-09, RF-10, EC-06). | T003 | `[//]` | `bancada/src/sinais.rs`, `bancada/src/veredito.rs` | 🟡 | `[X]` |
| T019 | Bancada: linha de comando e ciclo `ligar` completo (BA RF-01, RF-07, RF-09, RF-10). | T013, T014, T015, T016, T017, T018 | - | `bancada/src/main.rs`, `bancada/src/ciclo.rs` | 🟡 | `[X]` |

## Fase 4, Integração

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T020 | Primeiro boot na máquina virtual: rodar `cargo bancada ligar` e corrigir o que impedir a marca de sucesso. Registrar em «Notas de execução» o endereço de carga, o formato de pixel e os tempos medidos. | T019 | - | (vários) | 🟡 | `[X]` |
| T021 | Subcomando `referencia` com confirmação digitada, e gravação da primeira imagem de referência, depois de o agente examinar a foto (BA RF-12). | T020 | - | `bancada/src/ciclo.rs`, `bancada/referencia/tela-1280x800.png` | 🟡 | `[X]` |
| T022 | Subcomando `testar-falhas` com os modos `panico`, `trava` e `sem-nucleo` (BA RF-11). | T020 | `[//]` | `bancada/src/falhas.rs` | 🟡 | `[X]` |
| T023 | Verificação de robustez: 10 execuções seguidas de `ligar` com sucesso e nenhum QEMU sobrando; interrupção com SIGINT; compilação quebrada de propósito (código 3); cor de fundo alterada de propósito (`tela-diferente`). Desfazer as alterações de teste. | T021, T022 | - | (nenhum; só execução) | 🟡 | `[X]` |

## Fase 5, Polimento

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T024 | Conferir os limites: `uefi::` só em `firmware.rs`, `png::` só em `imagem.rs`, `ctrlc::` só em `sinais.rs`, uma única ocorrência da marca de sucesso no núcleo, tamanho dos binários, `cargo test` sem falha e sem avisos. | T023 | `[//]` | (nenhum; só verificação) | 🟢 | `[X]` |
| T025 | Ajustar o `onboarding.md` ao que foi medido (tempos e saídas reais). | T023 | `[//]` | `_reversa_forward/001-liga-na-maquina-virtual/onboarding.md` | 🟢 | `[X]` |
| T026 | `LEIAME` curto na raiz de cada pacote, dizendo o que é e apontando a especificação. | T023 | `[//]` | `passagem/LEIAME.md`, `carregador/LEIAME.md`, `nucleo/LEIAME.md`, `bancada/LEIAME.md` | 🟢 | `[X]` |

## Notas de execução

Execução de 2026-11-30, em modo autônomo. As 26 ações foram concluídas; nenhuma falhou.

### O que foi medido na máquina virtual (QEMU 10.2.1 com OVMF, sem aceleração)

- Endereço de carga do núcleo: 0x200000, livre no OVMF. A premissa P-02 (livre também no firmware do Vaio) continua sem prova.
- Vídeo entregue pelo firmware: 1280×800, formato `Bgr8`. A saída dos serviços de boot deu certo na primeira tentativa.
- Diário do caminho feliz: `IAGOS:CARREGADOR:INICIO 0.1.0`, `IAGOS:CARREGADOR:VIDEO 1280x800 Bgr8`, `IAGOS:CARREGADOR:SAIDA 1 tentativa(s)`, `IAGOS:NUCLEO:INICIO`, `IAGOS:NUCLEO:VIDEO 1280x800 Bgr8`, `IAGOS:NUCLEO:MEMORIA 40 regioes 212712 KiB livres`, `IAGOS:BOOT:OK`.
- Dez execuções seguidas de `cargo bancada ligar`: todas com `VEREDITO: sucesso`; total de 4292 a 4501 ms e boot de 3272 a 3484 ms (orçamentos: 30 s e 20 s). Nenhum processo do QEMU sobrou.
- `cargo bancada testar-falhas`: `panico` → `falha panico`; `trava` → `tempo-esgotado`; `sem-nucleo` → `falha nucleo-ausente`; `TESTAR-FALHAS: aprovado`, código 0, em cerca de 28 s.
- Foto: fundo (16, 21, 33) e «iagOS» em (231, 237, 245), centralizado, na caixa de (568, 368) a (715, 431).
- Tamanhos: `iagos.efi` com 28160 bytes (limite: 512 KiB) e `nucleo.elf` com 21432 bytes (limite: 256 KiB).
- `cargo test --workspace`: 148 testes (51 da bancada, 40 do carregador, 45 do núcleo e 12 da passagem), nenhum com falha e nenhum aviso de compilação.
- Robustez conferida à mão: SIGINT e SIGTERM durante o boot (código 3, veredito `interrompido`, nenhum QEMU sobrando); SIGKILL na bancada (o QEMU morre junto); OVMF ou QEMU ausente (código 3, com a lista do que falta); compilação quebrada de propósito (`compilacao-falhou`, código 3); cor de fundo trocada de propósito (`falha tela-diferente`, código 1). As duas alterações de propósito foram desfeitas e conferidas byte a byte.

### Onde a execução se afastou do plano

Carregador e núcleo:

1. Memória de `BootServicesCode` e `BootServicesData` vira `Carregador`, nunca `Livre`: parte dela ainda guarda a passagem e a pilha.
2. Ponteiro de pilha fora da faixa e quadro de vídeo incoerente também dão `passagem-invalida`.
3. Com zero KiB livres, o núcleo escreve `IAGOS:NUCLEO:AVISO sem-memoria-livre` e segue.
4. O modo `trava` para antes de qualquer escrita na serial; por isso o diário acaba em `IAGOS:CARREGADOR:SAIDA`.
5. O tratador de pânico repinta a tela e escreve a mensagem em (8, 8), com fator 1.
6. A seção `.got` entra na `.data` do núcleo (`nucleo/ligacao.ld`).
7. Arquivos a mais: `nucleo/src/inicio.rs` (a sequência de início, testável fora da máquina) e `carregador/src/caminho.rs` (a pasta de onde o carregador foi lançado).
8. O leitor de ELF exige `p_vaddr == p_paddr` e ignora `PT_LOAD` vazio.
9. `memoria::montar` junta regiões vizinhas do mesmo tipo.
10. Motivos de falha a mais no carregador: `memoria-insuficiente` e `panico-do-carregador`.
11. A serial espera o transmissor esvaziar antes de reconfigurar a porta, para não cortar a última linha do firmware.
12. As falhas saem como `IAGOS:BOOT:FALHA:<motivo> <detalhe>`.
13. A fonte ganhou a oitava linha para as letras `g j p q y` e perdeu a margem superior (ver a linha `corrected` da T006 no `progress.jsonl`).

Bancada:

14. Arquivos a mais: `bancada/src/json.rs` (escrita do `veredito.json` por código próprio) e `bancada/src/referencia.rs` (o plano punha o subcomando em `ciclo.rs`).
15. O núcleo quebrado é compilado em `target/quebra-panico/` e `target/quebra-trava/`, para não invalidar a compilação normal.
16. Variáveis de ambiente `IAGOS_QEMU`, `IAGOS_OVMF_CODE` e `IAGOS_OVMF_VARS` trocam os caminhos padrão.
17. O soquete do monitor vai para a pasta temporária quando o caminho passa de 100 bytes.
18. O QEMU recebe `PR_SET_PDEATHSIG`, com a declaração de `prctl` escrita à mão (sem a biblioteca `libc`).
19. O QEMU roda com a pasta da execução como diretório de trabalho; ao fim, `vars.fd`, `esp/` e o soquete são removidos.
20. A saída do compilador fica em `<pasta>/compilacao.txt`.
21. QEMU que termina com código zero sem marca no diário dá falha `maquina-desligou`.
22. Os erros de ambiente têm motivo: `compilacao-falhou`, `compilacao-nao-rodou`, `particao-efi-nao-montada`, `qemu-nao-subiu`, `monitor-indisponivel`, `foto-indisponivel`, `referencia-ausente`, `foto-ilegivel`, `referencia-ilegivel`, `interrompido` e `ambiente-incompleto`. A linha final é `VEREDITO: erro-de-ambiente <motivo>`, e o `veredito.json` também é gravado quando o erro acontece depois de a pasta existir.
23. O `veredito.json` ganhou o campo `detalhe`. No caso de resolução diferente da referência, as duas resoluções vão no `detalhe`, e o `motivo` é só `tela-diferente`.
24. Marca de falha sem motivo vira `desconhecido`.
25. `testar-falhas` termina com `TESTAR-FALHAS: aprovado` ou `reprovado`, e sai com código 3 se o que deu errado foi só erro de ambiente.
26. `referencia` sem confirmação sai com código 1.
27. A pasta de cada execução leva o sufixo `-<pid>`, e a saída do `ligar` traz a linha `registro: <veredito.json>`.
28. Na falha com marca, a bancada espera 500 ms antes da foto: a marca sai pela serial antes de a mensagem de pânico chegar à tela. Com isso, a foto do modo `panico` mostra a mensagem.
29. A primeira imagem de referência foi gravada pelo agente, depois de examinar a foto. A especificação previa a conferência pelo criador, que fica pendente.

### Imprecisões nos documentos, a corrigir no adendo

- O `roadmap.md` cita «a ação A-02»; neste arquivo ela é a `T003`.
- A especificação do carregador diz que a biblioteca `uefi` é MPL-2.0; o `cargo info uefi` mostra MIT OR Apache-2.0.
- A fonte deixou de ser estritamente 5×7 dentro da célula de 8×16 (decisão D-07, T006 e NM RF-05).

### Arquivo pré-existente alterado

- `.gitignore`: três linhas acrescentadas, para ignorar `target/`. Nenhum arquivo pré-existente foi apagado.

## Histórico de alterações

| Data | Alteração | Autor |
|------|-----------|-------|
| 2026-11-30 | Versão inicial gerada por `/reversa-to-do`, em execução autônoma | reversa |
| 2026-11-30 | As 26 ações executadas por `/reversa-coding`; notas de execução preenchidas | reversa |
