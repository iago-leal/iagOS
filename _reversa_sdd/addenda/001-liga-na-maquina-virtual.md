# Adendo: 001-liga-na-maquina-virtual

- **Feature:** `001-liga-na-maquina-virtual` (o iagOS liga na máquina virtual)
- **Data:** 2026-11-30
- **Cenário:** greenfield

## Vigência

Vigente desde 2026-11-30.

## Resumo da entrega

O iagOS passou a ligar na máquina virtual e a dizer o próprio nome. O firmware lança o carregador `iagos.efi`, que carrega o núcleo e lhe entrega a passagem de boot; o núcleo escreve o diário na porta serial, pinta a tela, escreve «iagOS» e termina com `IAGOS:BOOT:OK`. A bancada (`cargo bancada`) compila, liga a máquina virtual sem janela, lê o diário, fotografa a tela, compara com a imagem de referência e dá o veredito. O comando `testar-falhas` prova que pânico, travamento e núcleo ausente são acusados.

Foram concluídas 26 de 26 ações. Os 21 requisitos funcionais da feature (RF-01 a RF-21 do `requirements.md`) estão implementados. A instalação no Vaio real não faz parte desta entrega.

Medidas na máquina virtual, sem aceleração: ciclo completo em cerca de 4,4 s (meta do PRD: até 30 s); 10 boots seguidos com sucesso em 10; os 3 boots quebrados de propósito foram acusados.

## Impacto por artefato da extração

| Artefato | Seção | Tipo de impacto | Delta |
|---|---|---|---|
| `_reversa_sdd/prd.md` | 3. Métricas de sucesso | `componente-novo` | As três primeiras métricas (ciclo em até 30 s, 10 de 10 boots, 100 % das quebras acusadas) foram atingidas na máquina virtual; as duas do Vaio real continuam em aberto. |
| `_reversa_sdd/prd.md` | 4. Escopo (in) | `componente-novo` | O que é da máquina virtual está entregue; o que é do Vaio real fica para a feature de instalação. |
| `_reversa_sdd/sdd/passagem-de-boot.md` | 6. Requisitos Funcionais | `componente-novo` | RF-01 a RF-08 implementados no pacote `passagem` e na tabela de tradução do carregador. Ler o RF-07 assim: a memória de `BootServicesCode` e `BootServicesData` vira `Carregador`, nunca `Livre`. |
| `_reversa_sdd/sdd/passagem-de-boot.md` | 9. Modelo de Dados | `componente-novo` | A `PassagemDeBoot` tem 72 bytes. Ponteiro de pilha fora da faixa e quadro de vídeo incoerente também dão `passagem-invalida`. |
| `_reversa_sdd/sdd/carregador-uefi.md` | 6. Requisitos Funcionais | `componente-novo` | RF-01 a RF-12 implementados no pacote `carregador`. O núcleo é carregado em 0x200000, livre no OVMF; o leitor de ELF exige endereço virtual igual ao físico. As falhas saem como `IAGOS:BOOT:FALHA:<motivo> <detalhe>`. |
| `_reversa_sdd/sdd/carregador-uefi.md` | 10. Integrações e Dependências | `componente-novo` | A biblioteca `uefi` (versão 0.41) é MIT OR Apache-2.0, e não MPL-2.0 como está escrito. Ela fica só em `carregador/src/firmware.rs`. |
| `_reversa_sdd/sdd/carregador-uefi.md` | 11. Edge Cases e Tratamento de Erros | `componente-novo` | Há dois motivos de falha a mais: `memoria-insuficiente` e `panico-do-carregador`. O endereço do núcleo ocupado dá `endereco-do-nucleo-ocupado`. |
| `_reversa_sdd/sdd/nucleo-minimo.md` | 6. Requisitos Funcionais | `componente-novo` | RF-01 a RF-10 implementados no pacote `nucleo`. No RF-05, a fonte tem 95 glifos em célula de 8×16, com descida de uma linha nas letras `g j p q y`. No RF-08, o tratador de pânico repinta a tela e escreve a mensagem no canto superior esquerdo, em tamanho 1. |
| `_reversa_sdd/sdd/nucleo-minimo.md` | 11. Edge Cases e Tratamento de Erros | `componente-novo` | Com zero KiB livres, o núcleo escreve `IAGOS:NUCLEO:AVISO sem-memoria-livre` e segue. O modo `trava` para antes de qualquer escrita na serial. |
| `_reversa_sdd/sdd/bancada.md` | 6. Requisitos Funcionais | `componente-novo` | RF-01 a RF-14 implementados no pacote `bancada`. `testar-falhas` termina com `TESTAR-FALHAS: aprovado` ou `reprovado`; `referencia` sem confirmação sai com código 1; a pasta de cada execução é `target/bancada/<data-hora>-<pid>/`. |
| `_reversa_sdd/sdd/bancada.md` | 9. Modelo de Dados | `componente-novo` | O `veredito.json` tem também o campo `detalhe` (texto ou nulo), e é gravado nos erros de ambiente ocorridos depois de a pasta existir. A pasta guarda ainda `compilacao.txt`. A imagem de referência existe: `bancada/referencia/tela-1280x800.png`. |
| `_reversa_sdd/sdd/bancada.md` | 11. Edge Cases e Tratamento de Erros | `componente-novo` | Os erros de ambiente têm motivo na linha final (`VEREDITO: erro-de-ambiente <motivo>`). QEMU que termina sem marca dá falha `maquina-desligou`. Resolução diferente da referência dá `tela-diferente`, com as duas resoluções no `detalhe`. Na falha com marca, a foto é tirada 500 ms depois. |
| `_reversa_sdd/sdd/bancada.md` | 14. Open Questions | `componente-novo` | A primeira imagem de referência foi gravada pelo agente, depois de examinar a foto. A conferência pelo criador está pendente. |
| `_reversa_sdd/sdd/instalacao-no-vaio.md` | (toda a spec) | `componente-novo` | Não implementada nesta entrega. O carregador e o núcleo que ela instala já existem; a premissa de que 0x200000 está livre no firmware do Vaio continua sem prova. |

A lista completa das diferenças entre o plano e a execução está nas «Notas de execução» do `actions.md` da feature.

## Regras sob vigilância

Nenhuma. A tabela principal do `_reversa_forward/001-liga-na-maquina-virtual/regression-watch.md` está vazia, por ser entrega greenfield. As observações O001 a O021 desse arquivo registram os requisitos implementados, sem peso de regressão.

## Fontes

- `_reversa_forward/001-liga-na-maquina-virtual/legacy-impact.md`
- `_reversa_forward/001-liga-na-maquina-virtual/regression-watch.md`
- `_reversa_forward/001-liga-na-maquina-virtual/requirements.md`
- `_reversa_forward/001-liga-na-maquina-virtual/progress.jsonl`
- `_reversa_forward/001-liga-na-maquina-virtual/actions.md`
- `_reversa_forward/001-liga-na-maquina-virtual/roadmap.md`
