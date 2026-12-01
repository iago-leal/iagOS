# Roadmap: instalação no Vaio

> Identificador: `002-instalacao-no-vaio`
> Data: `2026-11-30`
> Requirements: `_reversa_forward/002-instalacao-no-vaio/requirements.md`
> Confidência: 🟢 CONFIRMADO, 🟡 INFERIDO, 🔴 LACUNA

> **Aviso:** este plano foi gerado em execução autônoma, no modo «não parar». As 2 `[DÚVIDA]` do requirements não foram esclarecidas; viraram as premissas da seção 4 e estão em `questions.md`, para revisão do usuário.

## 1. Resumo da abordagem

A bancada ganha o subcomando `cargo bancada vaio <investigar|instalar|remover>`. Ele copia o `iagos.efi` e o `nucleo.elf` para `\EFI\iagOS\` da partição EFI interna, e só para lá. Antes e depois de cada gravação, a ferramenta fotografa a partição (SHA-256 de cada arquivo) e a NVRAM (listagem do `efibootmgr -v`) e compara as duas fotografias.

Os fluxos não falam com o sistema diretamente. Eles usam uma interface própria, `Maquina`, com duas implementações: a real, que lança os programas do sistema por um módulo de fronteira, e a de ensaio, que trabalha numa pasta dentro de `target/` ou da pasta temporária, sem poder de administrador. Os testes usam a de ensaio e dublês dela.

Esta entrega termina com a ferramenta testada no ensaio e com `vaio investigar` rodado na máquina real, que é só leitura. A gravação na partição EFI de verdade e o boot real são passos do criador (RF-14) e ficam fora das ações automáticas.

## 2. Princípios aplicados

Não existe `.reversa/principles.md`. No lugar, valem as regras do `AGENTS.md` e as decisões registradas.

| Princípio | Como a feature se relaciona | Status |
|-----------|-----------------------------|--------|
| Decisão 0003 (Rust, sem base em Linux) | Tudo em Rust, no pacote `bancada`, que roda no computador de desenvolvimento. | atende |
| Decisão 0005 (máquina virtual no dia a dia, Vaio nos marcos) | `vaio instalar` só prossegue depois de o iagOS ligar na máquina virtual, no mesmo comando. | atende |
| Decisão 0008 (partição EFI interna; NVRAM intocada) | Grava só em `\EFI\iagOS\`; `efibootmgr` só lista; fotografias provam que o resto não mudou. | atende |
| Decisão 0009 (terceiros atrás de interface própria) | Nenhuma biblioteca nova; os programas do sistema ficam atrás de `sistema.rs`. | atende |
| `AGENTS.md`, regra 4 (discos reais) | Quadro com nome e tamanho do disco e confirmação digitada antes de cada gravação; a gravação real não é feita nesta entrega. | atende |

## 3. Decisões técnicas

| ID | Decisão | Justificativa | Alternativas descartadas | Confidência |
|----|---------|---------------|--------------------------|-------------|
| D-01 | Módulo `vaio` na bancada, em `bancada/src/vaio/`: `mod.rs` (linha de comando, constantes, interface `Maquina`), `fotografia.rs`, `investigar.rs`, `instalar.rs`, `remover.rs`, `roteiro.rs`, `ensaio.rs`, `real.rs`. | A bancada já tem a compilação, o ciclo da máquina virtual e a confirmação digitada. | Pacote novo no workspace: duplicaria `ambiente` e `ciclo`. | 🟡 |
| D-02 | Interface própria `Maquina` entre os fluxos e a máquina, com `MaquinaReal` e `MaquinaDeEnsaio`. | O mesmo fluxo roda no real e no ensaio (RF-12), e os testes trocam a máquina por dublês que erram de propósito. | Condicionais «se ensaio» espalhadas pelos fluxos. | 🟡 |
| D-03 | Módulo de fronteira `bancada/src/sistema.rs`: único lugar que lança `findmnt`, `lsblk`, `efibootmgr -v`, `sudo`, `mkdir`, `cp`, `rm`, `rmdir` e `sync`, e que lê `/sys`. Sempre com `LC_ALL=C` e saída `-P -b` (`CHAVE="valor"`, em bytes). | Decisão 0009 e RNF «Isolamento». Os formatos foram medidos (ver `investigation.md`). | Ler `/proc/self/mountinfo` e `/sys/block` à mão: mais código para o mesmo dado. | 🟢 |
| D-04 | SHA-256 próprio, em `bancada/src/sha256.rs`, testado com os vetores do padrão e contra o `sha256sum` do sistema. | Sem dependência nova; o hash é a prova central da feature e precisa funcionar igual no ensaio e nos testes. | Lançar `sha256sum` para cada arquivo; adotar uma biblioteca. | 🟡 |
| D-05 | Modo de ensaio pela opção `--ensaio <pasta>`. A pasta faz o papel do ponto de montagem. O caminho é resolvido (sem `..` nem atalhos) e só é aceito dentro de `<raiz>/target/` ou da pasta temporária do sistema, e nunca se contiver a pasta de resultados. Identidade e NVRAM são simuladas; a gravação usa `std::fs`, sem `sudo`. A primeira linha da saída, a do veredito e os arquivos gerados levam a marca `ENSAIO`. | RN-07 e RF-12. Resolver o caminho impede que um atalho leve o ensaio a `/boot/efi`. | Variável de ambiente; ensaio sobre uma imagem de disco montada, que exigiria poder de administrador. | 🟡 |
| D-06 | Resultados em `target/bancada/vaio/` (real) e `target/bancada/vaio-ensaio/` (ensaio). | RF-12 pede pasta separada; `target/` já é ignorado pelo Git. | Pasta por execução, como no ciclo: o requirements fixa os nomes dos quatro arquivos. | 🟢 |
| D-07 | Fotografia: percurso recursivo sem seguir atalhos; cada entrada tem tipo, tamanho, SHA-256 e caminho relativo, em ordem; separação entre «fora» e «dentro» de `EFI/iagOS`, sem diferenciar maiúsculas de minúsculas; a NVRAM é a saída inteira do `efibootmgr -v`. A comparação é feita sobre as estruturas em memória; os arquivos `antes.txt` e `depois.txt` são o registro. | RN-04, RF-04 e RF-06. A partição é FAT, que não diferencia maiúsculas. | Comparar os dois arquivos de texto: frágil. | 🟡 |
| D-08 | Gravação real por comandos exatos, um processo por comando, sem shell: `sudo mkdir`, `sudo cp --`, `sync -f` (sem `sudo`), `sudo rm --` e `sudo rmdir`. A remoção apaga, um a um, os arquivos listados no quadro; não há `rm -r`. | RF-03 pede os comandos exatos no quadro; apagar por lista impede que um erro de caminho leve outra pasta. | `sudo rm -r`; rodar a bancada inteira como administrador (fere a RN-06). | 🟡 |
| D-09 | Poder de administrador, nesta ordem: autorização já aberta (`sudo -n true`); ou a opção `--arquivo-da-senha <arquivo>`, em que a bancada abre o arquivo e o entrega como entrada padrão de `sudo -S -p ''`, sem ler o conteúdo. Sem nenhuma das duas, para antes da confirmação e imprime os comandos, um por linha. | RF-09 e RN-06. O caminho do arquivo não é segredo; a senha nunca passa pela bancada. | Caminho do arquivo fixo no código; ler a senha e repassá-la. | 🟡 |
| D-10 | Linha de comando: `cargo bancada vaio <ação> [--ensaio <pasta>] [--arquivo-da-senha <arquivo>]`. Só `instalar` confere o ambiente da máquina virtual. | `investigar` e `remover` não precisam de QEMU nem de OVMF. | Três subcomandos de primeiro nível. | 🟡 |
| D-11 | `ciclo::Execucao` passa a expor os binários compilados. `vaio instalar` roda o ciclo com comparação da tela, e instala a partir desses caminhos; o hash mostrado no quadro é o mesmo conferido depois da cópia. | RN-05 e RF-13: instala-se o que acabou de ligar. Se a origem mudar entre o quadro e a cópia, a conferência acusa. | Compilar de novo para instalar. | 🟡 |
| D-12 | Confirmação com as palavras `INSTALAR` e `REMOVER`, lidas da entrada padrão, nos moldes de `referencia.rs`. Os fluxos recebem o leitor e o escritor como parâmetros. | RN-03. Os testes respondem por um leitor em memória e leem a saída. | Opção `--sim`, que anularia a confirmação. | 🟢 |
| D-13 | Códigos de saída: 0 feito, ou nada a remover; 1 recusa, falta de confirmação, cópia que não confere ou diferença fora da pasta; 3 erro de uso ou de ambiente. Se a máquina virtual falhar, `instalar` devolve o código do veredito dela. A última linha é `VEREDITO: <resultado> [motivo]`. | Mesma convenção dos outros subcomandos. | Códigos novos só para o `vaio`. | 🟡 |
| D-14 | O roteiro leva ao iagOS pelo console do GRUB, com `chainloader`. | Único caminho medido que não grava nada fora de `\EFI\iagOS\` (premissa P-01). | Entrada nova no GRUB e registro na NVRAM: exigem autorização expressa (NG-01). | 🟡 |
| D-15 | Nenhuma dependência nova; os `Cargo.toml` não mudam. | RNF «Isolamento». | - | 🟢 |

## 4. Premissas

| Premissa | Origem (`requirements.md` seção) | Risco se errada |
|----------|----------------------------------|-----------------|
| P-01: o criador lança o iagOS pelo console do GRUB: Esc no boot, tecla `c`, `search --no-floppy --fs-uuid --set=root 4599-11D6`, `chainloader /EFI/iagOS/iagos.efi`, `boot`. | 10, primeira `[DÚVIDA]` (OQ-01) | O GRUB assinado pode recusar o `chainloader`, ou o firmware pode não entregar o vídeo como no OVMF. O teste real não acontece por este caminho; as outras saídas (entrada no GRUB ou registro na NVRAM) exigem autorização expressa. Nada é gravado até lá. |
| P-02: não é preciso abrir o menu de boot do firmware Sony; Esc no boot já abre o GRUB, como o usuário anotou em 2026-10-05. | 10, segunda `[DÚVIDA]` (OQ-02) | Se o Esc não abrir o GRUB, o roteiro para no passo 2. O Ubuntu liga normalmente e nada foi alterado. |
| P-03: no firmware do Vaio, o endereço 0x200000 está livre, como no OVMF (herdada da feature 001). | 10, premissa herdada | O carregador mostra `IAGOS:BOOT:FALHA:endereco-do-nucleo-ocupado` por 10 s e devolve o controle. O roteiro diz o que fazer. |

## 5. Delta arquitetural

| Componente | Arquivo de origem | Tipo de mudança | Resumo |
|------------|-------------------|-----------------|--------|
| `instalacao-no-vaio` | `_reversa_sdd/sdd/instalacao-no-vaio.md` | componente-novo | Subcomando `vaio` com `investigar`, `instalar` e `remover`, fotografias, roteiro e modo de ensaio. |
| `bancada` | `_reversa_sdd/sdd/bancada.md` | contrato-alterado | A linha de comando aceita `vaio <ação>` com opções; os outros subcomandos seguem com um argumento só. `Execucao` expõe os binários. |
| `bancada` | `_reversa_sdd/sdd/bancada.md` | componente-novo | Módulos `sha256` e `sistema` (fronteira com os programas do sistema). |
| `carregador-uefi` | `_reversa_sdd/sdd/carregador-uefi.md` | (sem mudança) | Já procura o `nucleo.elf` na própria pasta; `\EFI\iagOS\` funciona sem alteração. |

## 6. Delta no modelo de dados

Uma pasta nova na partição EFI (`\EFI\iagOS\`, com dois arquivos) e quatro arquivos de texto por pasta de resultados. Nenhum arquivo versionado novo além do código.

Detalhe completo em: `_reversa_forward/002-instalacao-no-vaio/data-delta.md`

## 7. Delta de contratos externos

Nenhum contrato externo é afetado: a ferramenta só lê a saída de programas do sistema. O diretório `interfaces/` foi omitido.

## 8. Plano de migração

n/a. Não há dados a migrar. A reversão da instalação é o próprio `cargo bancada vaio remover`.

## 9. Riscos e mitigações

| Risco | Impacto | Probabilidade | Mitigação |
|-------|---------|---------------|-----------|
| Um erro da ferramenta grava fora de `\EFI\iagOS\`. | Alto (o Ubuntu pode não ligar) | Baixa | Sem `sudo`, `/boot/efi` não aceita escrita; os destinos são montados a partir de constantes; as fotografias acusam qualquer diferença; os testes rodam só no ensaio. |
| O ensaio é apontado para a partição de verdade. | Alto | Baixa | Caminho resolvido e aceito só dentro de `target/` ou da pasta temporária; teste com `/boot/efi` e com atalho. |
| Queda de energia durante a cópia (bateria inutilizada). | Médio (arquivo parcial em `\EFI\iagOS\`) | Baixa | Os arquivos do Ubuntu não são abertos para escrita; a execução seguinte mostra o hash do arquivo parcial; `remover` limpa. |
| O `chainloader` do GRUB não lança o iagOS no Vaio (P-01). | Médio (teste real adiado) | Média | Roteiro com o que observar e como voltar; saídas alternativas descritas em `investigation.md`, todas dependentes de autorização. |
| O `chainloader` lança o carregador sem o caminho do arquivo (`file_path` vazio). | Médio (o núcleo não é achado) | Média | O carregador já cai na falha limpa `nucleo-ausente` e devolve o controle; o roteiro manda fotografar essa mensagem e relatar. |
| A senha do sudo vaza. | Alto | Baixa | A bancada nunca lê o arquivo: só o entrega ao `sudo`. Teste confere que a saída e os argumentos não trazem o conteúdo do arquivo. |
| O formato de saída de `findmnt`, `lsblk` ou `efibootmgr` muda. | Baixo (a ferramenta recusa) | Baixa | Campo ausente é erro, e erro encerra antes de gravar. |

## 10. Critério de pronto

- [ ] Todas as ações do `actions.md` marcadas `[X]`
- [ ] `cargo test --workspace` sem falhas, com testes para os 13 cenários de aceite
- [ ] `cargo bancada vaio instalar --ensaio <pasta>` e `remover --ensaio <pasta>` rodados de ponta a ponta, com «0 diferenças»
- [ ] `cargo bancada vaio investigar` rodado na máquina real, com a partição EFI igual antes e depois
- [ ] `cargo bancada ligar` e `cargo bancada testar-falhas` continuam aprovados
- [ ] Nenhuma gravação na partição EFI de verdade nem na NVRAM durante a implementação
- [ ] `regression-watch.md` gerado
- [ ] `cross-check.md`: não executado (etapas opcionais desligadas na entrevista)

## 11. Histórico de alterações

| Data | Alteração | Autor |
|------|-----------|-------|
| 2026-11-30 | Versão inicial gerada por `/reversa-plan`, em execução autônoma | reversa |
