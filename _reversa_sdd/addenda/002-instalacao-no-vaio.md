# Adendo: 002-instalacao-no-vaio

- **Feature:** `002-instalacao-no-vaio` (instalação no Vaio)
- **Data:** 2026-12-01
- **Cenário:** greenfield

## Vigência

Vigente desde 2026-12-01.

## Resumo da entrega

A bancada ganhou o subcomando `cargo bancada vaio <investigar|instalar|remover>`, que leva o iagOS da máquina virtual à partição EFI interna do Vaio. A ferramenta só grava em `EFI/iagOS`. Antes, mostra o quadro com o disco e os comandos exatos e exige a palavra `INSTALAR` ou `REMOVER`. Cada gravação fica entre duas fotografias da partição (SHA-256 de cada arquivo) e da NVRAM (`efibootmgr -v`), e qualquer diferença fora da pasta é falha. A instalação só copia o que acabou de ligar na máquina virtual, no mesmo comando. Com `--ensaio <pasta>`, uma pasta dentro de `target/` ou da pasta temporária faz o papel da partição.

Foram concluídas 19 de 19 ações. Os requisitos RF-01 a RF-13 do `requirements.md` estão implementados e testados no ensaio (os 13 cenários de aceite têm teste). `vaio investigar` rodou na máquina real, só lendo. **Não entra nesta entrega** a instalação real nem o teste de boot no Vaio (RF-14 do requirements, RF-10 da spec): é um passo do criador, com autorização de administrador. Até lá, a partição EFI real e a NVRAM seguem intocadas, o que foi conferido por hash antes e depois de cada execução.

## Impacto por artefato da extração

| Artefato | Seção | Tipo de impacto | Delta |
|---|---|---|---|
| `_reversa_sdd/prd.md` | 4. Escopo (in) | `componente-novo` | A ferramenta de instalação no Vaio existe e foi provada no ensaio; o teste no Vaio real continua em aberto e depende do criador. |
| `_reversa_sdd/prd.md` | 3. Métricas de sucesso | `componente-novo` | As duas métricas do Vaio real continuam em aberto: falta a instalação real e a foto do criador. |
| `_reversa_sdd/sdd/instalacao-no-vaio.md` | 6. Requisitos Funcionais | `componente-novo` | RF-01 a RF-09 implementados em `bancada/src/vaio/`; o RF-10 (registro do teste real) fica para o passo do criador. No RF-08, o caminho de boot é o console do GRUB com `chainloader` (premissas P-01 e P-02 do roadmap da feature), não o menu do firmware. No RF-09, o poder de administrador vem de `sudo -v` digitado antes ou de `--arquivo-da-senha <arquivo>`, entregue ao `sudo` sem leitura. Sem nenhum dos dois, a ferramenta só lista os comandos, um por linha (`recusado sem-autorizacao`). |
| `_reversa_sdd/sdd/instalacao-no-vaio.md` | 6.3 Fluxos Alternativos | `componente-novo` | O fluxo alternativo A não chegou a ser preciso: o GRUB do Ubuntu tem `chainloader` e lança o carregador sem gravar nada fora de `EFI/iagOS`. Ainda falta prova no Vaio real. |
| `_reversa_sdd/sdd/instalacao-no-vaio.md` | 8. Design e Interface | `componente-novo` | Os resultados e motivos possíveis da linha final estão nas «Notas de execução» do `actions.md`. Com `--ensaio`, a saída, os vereditos e os arquivos gerados levam a marca `ENSAIO`. |
| `_reversa_sdd/sdd/instalacao-no-vaio.md` | 9. Modelo de Dados | `componente-novo` | Os resultados do ensaio vão para `target/bancada/vaio-ensaio/`. A fotografia separa «fora de EFI/iagOS» e «EFI/iagOS» sem diferenciar maiúsculas, e o `depois.txt` traz a comparação no fim. |
| `_reversa_sdd/sdd/instalacao-no-vaio.md` | 11. Edge Cases e Tratamento de Erros | `componente-novo` | EC-01 a EC-05 e EC-07 implementados e testados. A EC-06 (queda de energia) é coberta pela conferência por hash e por `vaio remover`. A gravação interrompida dá `falha gravacao-falhou` e indica `vaio remover`. |
| `_reversa_sdd/sdd/instalacao-no-vaio.md` | 14. Open Questions | `componente-novo` | OQ-01 e OQ-02 viraram as premissas P-01 e P-02 da feature: console do GRUB e Esc no boot. Elas só se provam no teste real; a revisão é do criador, em `questions.md` da feature. |
| `_reversa_sdd/sdd/bancada.md` | 6. Requisitos Funcionais | `componente-novo` | A bancada aceita também `vaio <ação>` com opções. O resultado de um ciclo expõe os binários compilados. Os programas do sistema usados pela instalação só são lançados em `bancada/src/sistema.rs`, e o SHA-256 é próprio (`bancada/src/sha256.rs`); não há biblioteca nova. |
| `_reversa_sdd/sdd/carregador-uefi.md` | 6. Requisitos Funcionais | `componente-novo` | Sem mudança de código. A instalação em `\EFI\iagOS\` depende de o carregador achar `nucleo.elf` na própria pasta, o que já está coberto por teste. Se o `chainloader` entregar o caminho vazio, a falha é `nucleo-ausente`, e o roteiro manda relatar. |

A lista completa das diferenças entre o plano e a execução está nas «Notas de execução» do `actions.md` da feature.

## Regras sob vigilância

Nenhuma. A tabela principal do `_reversa_forward/002-instalacao-no-vaio/regression-watch.md` está vazia, por ser entrega greenfield. As observações O001 a O015 desse arquivo registram os requisitos implementados, sem peso de regressão.

## Fontes

- `_reversa_forward/002-instalacao-no-vaio/legacy-impact.md`
- `_reversa_forward/002-instalacao-no-vaio/regression-watch.md`
- `_reversa_forward/002-instalacao-no-vaio/requirements.md`
- `_reversa_forward/002-instalacao-no-vaio/progress.jsonl`
- `_reversa_forward/002-instalacao-no-vaio/actions.md`
- `_reversa_forward/002-instalacao-no-vaio/roadmap.md`
- `_reversa_forward/002-instalacao-no-vaio/questions.md`
