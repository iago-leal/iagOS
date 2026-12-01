# Actions: instalação no Vaio

> Identificador: `002-instalacao-no-vaio`
> Data: `2026-11-30`
> Roadmap: `_reversa_forward/002-instalacao-no-vaio/roadmap.md`

## Resumo

| Métrica | Valor |
|---------|-------|
| Total de ações | 19 |
| Paralelizáveis (`[//]`) | 11 |
| Maior cadeia de dependência | 9 (T002 → T004 → T007 → T005 → T011 → T013 → T014 → T017 → T018) |

Nenhuma ação grava na partição EFI de verdade nem na NVRAM. A instalação real e o boot real (RF-14) são passos do criador e não entram aqui.

## Fase 1, Preparação

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T001 | SHA-256 próprio: de bytes e de arquivo (leitura em blocos), saída em hexadecimal. Testes com os vetores do padrão (vazio, `abc`, mensagem de 448 bits, um milhão de `a`) e contra o `sha256sum` do sistema (D-04). | - | `[//]` | `bancada/src/sha256.rs` | 🟡 | `[X]` |
| T002 | Fronteira com os programas do sistema: leitor de linhas `CHAVE="valor"`; execução com `LC_ALL=C`; `findmnt` (montagem e espaço livre), `lsblk` (partição e disco), `efibootmgr -v`, firmware e Secure Boot pelo `/sys`; comandos de gravação com e sem `sudo`. Testes do leitor com as saídas medidas no `investigation.md` (D-03, RF-02, RF-09). | - | `[//]` | `bancada/src/sistema.rs` | 🟢 | `[X]` |
| T003 | `Execucao` passa a expor os binários que o ciclo compilou e ligou; os testes do ciclo continuam passando (D-11, RF-13). | - | `[//]` | `bancada/src/ciclo.rs` | 🟡 | `[X]` |
| T004 | Esqueleto do módulo `vaio`: constantes (UUID, PTUUID, pasta `EFI/iagOS`, 2 MiB), tipos `Particao`, `Disco` e `Firmware`, interface `Maquina`, ações e opções da linha de comando, com o leitor de argumentos testado (`--ensaio`, `--arquivo-da-senha`, ação desconhecida, argumento a mais). Registrar os módulos novos no `main.rs` (D-01, D-02, D-10). | T001, T002 | - | `bancada/src/vaio/mod.rs` | 🟡 | `[X]` |

## Fase 2, Testes

Os testes unitários ficam no mesmo arquivo do módulo que testam e são escritos na mesma ação (fase 3). Esta fase só prepara o que eles compartilham.

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T005 | Apoio dos testes: pasta de ensaio temporária com `EFI/ubuntu` e `EFI/BOOT` preenchidas, e uma máquina dublê, sobre a de ensaio, que erra de propósito: identidade diferente, sem montagem, sem espaço, sem autorização, cópia corrompida, arquivo de fora alterado e NVRAM alterada. | T004, T007 | - | `bancada/src/vaio/apoio.rs` | 🟡 | `[X]` |

## Fase 3, Núcleo

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T006 | Fotografia: percurso da partição sem seguir atalhos, entradas em ordem com tipo, tamanho e SHA-256, separação entre fora e dentro de `EFI/iagOS` sem diferenciar maiúsculas, texto do arquivo e comparação (alterado, criado, apagado, NVRAM alterada). Testes de cada tipo de diferença (RN-04, RF-04, RF-06, D-07). | T001, T004 | `[//]` | `bancada/src/vaio/fotografia.rs` | 🟡 | `[X]` |
| T007 | Máquina de ensaio: aceita a pasta só dentro de `target/` ou da pasta temporária, com o caminho resolvido; recusa a pasta de resultados; identidade e NVRAM simuladas; gravação por `std::fs`, sem `sudo`. Testes com `/boot/efi`, com atalho para fora e com pasta válida (RN-07, RF-12, D-05). | T002, T004 | `[//]` | `bancada/src/vaio/ensaio.rs` | 🟡 | `[X]` |
| T008 | Máquina real: partição pelo ponto `/boot/efi`, disco pelo `lsblk`, NVRAM, firmware e Secure Boot; autorização por `sudo -n` ou pelo arquivo entregue como entrada padrão; lista e execução dos comandos exatos de gravação. Testes da montagem dos comandos e de que o conteúdo do arquivo da senha não aparece em argumento algum (RF-02, RF-09, RN-06, D-08, D-09). | T002, T004 | `[//]` | `bancada/src/vaio/real.rs` | 🟡 | `[X]` |
| T009 | `investigar`: confere a montagem, monta e grava `investigacao.txt` com todas as seções, imprime o resumo e o veredito. Teste: o relatório tem todas as seções e a pasta fica igual (RF-01). | T006 | `[//]` | `bancada/src/vaio/investigar.rs` | 🟡 | `[X]` |
| T010 | Roteiro do teste real: como chegar ao iagOS pelo console do GRUB, o que deve aparecer e o que fotografar, como voltar ao Ubuntu, o que fazer com cada mensagem de falha. Teste: o texto traz os comandos da premissa P-01 e o UUID da partição (RF-08, D-14). | T004 | `[//]` | `bancada/src/vaio/roteiro.rs` | 🟡 | `[X]` |
| T011 | `instalar`: conferências antes da confirmação (montagem, identidade, espaço, autorização), quadro com disco, partição, origens com hash, hash antigo quando houver e comandos exatos; palavra `INSTALAR`; `antes.txt`; cópia, descarga e conferência dos hashes; `depois.txt`, comparação e roteiro. Testes dos cenários de aceite com o dublê (RF-02 a RF-06, RF-09 a RF-11, RN-01 a RN-06). | T005, T006, T010 | `[//]` | `bancada/src/vaio/instalar.rs` | 🟡 | `[X]` |
| T012 | `remover`: sem a pasta, informa e sai sem perguntar; com ela, quadro com os arquivos e os comandos, palavra `REMOVER`, fotografias e comparação. Teste: depois de instalar e remover, a pasta de ensaio volta a ser igual à de antes (RF-07). | T005, T006 | `[//]` | `bancada/src/vaio/remover.rs` | 🟡 | `[X]` |

## Fase 4, Integração

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T013 | Ligar tudo: `vaio::rodar` escolhe a máquina e a pasta de resultados, e `instalar` só chama o fluxo depois de `ciclo::executar` dar sucesso, usando os binários devolvidos; `main.rs` aceita `vaio <ação>` com as opções e a ajuda descreve o subcomando (RF-12, RF-13, D-06, D-10, D-13). | T003, T008, T009, T011, T012 | - | `bancada/src/main.rs`, `bancada/src/vaio/mod.rs` | 🟡 | `[X]` |
| T014 | Ensaio de ponta a ponta pela linha de comando, sobre uma cópia da partição em `target/`: instalar com `INSTALAR`, responder `sim`, instalar por cima, remover com `REMOVER`, nada a remover, pasta de ensaio em `/boot/efi`. Conferir com `sha256sum` que `/boot/efi` ficou igual. | T013 | - | (nenhum; só execução) | 🟡 | `[X]` |
| T015 | `cargo bancada vaio investigar` na máquina real (só leitura): relatório completo, partição igual antes e depois, tempo da fotografia medido. | T013 | `[//]` | (nenhum; só execução) | 🟢 | `[X]` |
| T016 | Modo real sem autorização, com a entrada padrão vazia: `vaio instalar` para antes da confirmação e lista os comandos, um por linha; `vaio remover` informa que não há o que remover. Conferir que `/boot/efi` e a NVRAM ficaram iguais (RF-09). | T013 | - | (nenhum; só execução) | 🟡 | `[X]` |

## Fase 5, Polimento

| ID | Descrição | Dependências | Paralelismo | Arquivo alvo | Confidência | Status |
|----|-----------|--------------|-------------|--------------|-------------|--------|
| T017 | Regressão e limites: `cargo test --workspace` sem falha e sem aviso, `cargo bancada ligar` e `testar-falhas` aprovados, programas do sistema lançados só em `sistema.rs`, nenhum `Cargo.toml` alterado, `efibootmgr` só com `-v`. | T014, T015, T016 | - | (nenhum; só verificação) | 🟢 | `[X]` |
| T018 | Ajustar o `onboarding.md` ao que foi medido (saídas e tempos reais). | T017 | `[//]` | `_reversa_forward/002-instalacao-no-vaio/onboarding.md` | 🟢 | `[X]` |
| T019 | Acrescentar o subcomando `vaio` ao `LEIAME` da bancada. | T017 | `[//]` | `bancada/LEIAME.md` | 🟢 | `[X]` |

## Notas de execução

Execução de 2026-11-30 a 2026-12-01, em modo autônomo. As 19 ações foram concluídas; nenhuma falhou. Nada foi gravado na partição EFI de verdade nem na NVRAM: as duas foram conferidas por SHA-256 e pela saída do `efibootmgr -v` antes e depois de cada execução real, sem nenhuma diferença.

### O que foi medido

- `cargo test --workspace`: 191 testes (94 da bancada, dos quais 43 novos; 40 do carregador; 45 do núcleo; 12 da passagem), nenhum com falha e nenhum aviso de compilação.
- Ensaio de ponta a ponta sobre uma cópia da partição em `target/ensaio-vaio/`: `instalar` com `INSTALAR` (código 0, «0 diferenças», cerca de 6,5 s com a máquina virtual); `sim`, `instalar` e resposta vazia dão `cancelado`, código 1; instalar por cima mostra o hash antigo e o novo e não recria a pasta; `remover` com `REMOVER` (código 0, «0 diferenças»), e a pasta de ensaio volta a ser idêntica à partição original; rodar de novo dá `nada-a-remover`, código 0; `--ensaio /boot/efi` e um atalho para `/boot/efi` dentro de `target/` dão `erro-de-uso ensaio-fora-do-lugar`, código 3.
- `cargo bancada vaio investigar` na máquina real: disco `sda` KINGSTON SA400S37480G, 480,1 GB, PTUUID confere; partição `/dev/sda1` vfat, UUID `4599-11D6` confere, 1,1 GB livres; firmware SVF14N13CXB R0220DD (10/28/2013); Secure Boot desabilitado; `EFI/iagOS` não existe; 8 arquivos fotografados em 677 ms (compilação de depuração).
- `cargo bancada vaio instalar` real, sem autorização de administrador (`sudo -n true` falha) e com a entrada vazia: liga na máquina virtual, mostra o quadro, lista os quatro comandos, um por linha, e termina com `VEREDITO: recusado sem-autorizacao`, código 1. `cargo bancada vaio remover` real: `nada-a-remover`, código 0.
- `cargo bancada ligar`: `VEREDITO: sucesso`. `cargo bancada testar-falhas`: `TESTAR-FALHAS: aprovado`.

### Onde a execução se afastou do plano

1. A interface `Maquina` grava por passos (`Passo`: criar pasta, copiar, descarregar, apagar, apagar pasta). Cada máquina descreve o comando exato de um passo e o executa; os fluxos montam o plano e o mostram no quadro.
2. O fluxo comum das duas fotografias e da comparação ficou em `vaio/mod.rs` (`gravar_entre_fotografias`), usado por `instalar` e `remover`.
3. Vereditos usados: `investigado`, `instalado`, `removido`, `nada-a-remover` (código 0); `cancelado`, `recusado <motivo>` e `falha <motivo>` (código 1); `erro-de-ambiente <motivo>` e `erro-de-uso ensaio-fora-do-lugar` (código 3). Motivos de recusa: `particao-nao-montada`, `identidade-diferente`, `espaco-insuficiente` e `sem-autorizacao`. Motivos de falha: `diferenca-fora-da-pasta`, `gravacao-falhou`, `copia-nao-confere`, `remocao-incompleta` e `fotografia-de-depois-falhou`. Quando há mais de uma falha, a diferença fora da pasta vem primeiro, depois a gravação interrompida e por último a cópia.
4. `investigar` não recusa identidade diferente: só a mostra como «NÃO confere». Partição não montada dá `recusado particao-nao-montada`, código 1, como em `instalar`.
5. `--ensaio` junto com `--arquivo-da-senha` é erro de uso: o ensaio nunca usa poder de administrador.
6. A pasta de ensaio também é recusada quando é a própria `target/` ou a própria pasta temporária, ou quando se mistura com `target/bancada/`.
7. No ensaio, a partição simulada informa 1 GB livre, e o disco simulado informa 0 B.
8. Os comandos do quadro levam aspas quando o caminho tem espaço (a raiz do repositório fica em «Área de trabalho»), no ensaio e na máquina real.
9. Depois de uma gravação interrompida ou de uma cópia que não confere, a saída indica `cargo bancada vaio remover` para limpar.
10. `sha256::de_bytes` só existe nos testes; a ferramenta usa `de_arquivo`.
11. Ficou sem medição: se `sync -f` sobre `/boot/efi/EFI/iagOS` funciona sem `sudo`. Só a primeira instalação real responde a isso. Se falhar, a cópia já terá sido feita e conferida, e a saída dirá `gravacao-falhou`.

### Arquivos pré-existentes alterados

- `bancada/src/ciclo.rs` (o `Execucao` expõe os binários), `bancada/src/main.rs` (subcomando `vaio` e ajuda) e `bancada/LEIAME.md`. Os três foram criados pela feature 001 nesta mesma execução autônoma. Nenhum arquivo foi apagado.

## Histórico de alterações

| Data | Alteração | Autor |
|------|-----------|-------|
| 2026-11-30 | Versão inicial gerada por `/reversa-to-do`, em execução autônoma | reversa |
| 2026-12-01 | As 19 ações executadas por `/reversa-coding`; notas de execução preenchidas | reversa |
