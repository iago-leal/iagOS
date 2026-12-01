# Requirements: instalação no Vaio

> Identificador: `002-instalacao-no-vaio`
> Data: `2026-11-30`
> Pasta da extração reversa: `_reversa_sdd/`
> Confidência: 🟢 CONFIRMADO, 🟡 INFERIDO, 🔴 LACUNA / DÚVIDA

## 1. Resumo executivo

Esta feature entrega a ferramenta que leva o iagOS da máquina virtual ao disco do Vaio: três subcomandos da bancada (`vaio investigar`, `vaio instalar` e `vaio remover`). A ferramenta copia o carregador e o núcleo para a pasta `\EFI\iagOS\` da partição EFI interna (a partição de onde o firmware lança os sistemas), só depois da confirmação digitada do criador, e prova por hash (a impressão digital de um arquivo) que o Ubuntu e a NVRAM (a memória de configuração do firmware) ficaram iguais. Nesta entrega, a ferramenta é provada numa pasta de ensaio e a investigação roda na máquina real, só lendo. A gravação na partição real e o boot de verdade ficam para um passo do criador, fora desta entrega.

## 2. Contexto a partir do legado

Não há legado. As fontes abaixo são os artefatos do pipeline de projeto novo e o adendo da feature 001.

| Fonte | Trecho relevante | Confidência |
|-------|------------------|-------------|
| `_reversa_sdd/prd.md#4-escopo-in` | O marco 1 inclui o teste no Vaio real, pela partição EFI interna. | 🟡 |
| `_reversa_sdd/prd.md#8-riscos` | O firmware Sony R0220DD pode não oferecer um arquivo `.efi` que não esteja registrado na NVRAM. | 🟡 |
| `_reversa_sdd/sdd/instalacao-no-vaio.md#6-requisitos-funcionais` | RF-01 a RF-10: investigar só lendo, identificar o disco por UUID e PTUUID, confirmar com a palavra `INSTALAR`, fotografar antes e depois, gravar só em `\EFI\iagOS\`, remover, roteiro do teste. | 🟡 |
| `_reversa_sdd/sdd/instalacao-no-vaio.md#4-non-goals-fora-do-escopo` | Sem escrita na NVRAM, sem outro disco, sem virar opção padrão, sem Secure Boot (a verificação de assinatura do firmware), sem alterar o GRUB (o carregador do Ubuntu). | 🟡 |
| `_reversa_sdd/sdd/instalacao-no-vaio.md#11-edge-cases-e-tratamento-de-erros` | EC-01 a EC-07: partição não montada, identidade diferente, pouco espaço, instalação anterior, diferença detectada, queda de energia, comando barrado. | 🟡 |
| `_reversa_sdd/sdd/instalacao-no-vaio.md#13-plano-de-rollout` | Instalar só o que passou na máquina virtual; primeiro a investigação, depois o caminho de boot, depois a cópia. | 🟡 |
| `_reversa_sdd/sdd/instalacao-no-vaio.md#14-open-questions` | OQ-01: como o criador lança o carregador. OQ-02: como se abre o menu de boot do firmware. | 🔴 |
| `_reversa_sdd/sdd/carregador-uefi.md#6-requisitos-funcionais` | O carregador lê `nucleo.elf` da pasta de onde ele próprio foi lançado. | 🟡 |
| `_reversa_sdd/addenda/001-liga-na-maquina-virtual.md#impacto-por-artefato-da-extração` | O carregador (`iagos.efi`) e o núcleo existem e ligam na máquina virtual; a premissa de que o endereço 0x200000 está livre no firmware do Vaio continua sem prova; a falha `endereco-do-nucleo-ocupado` devolve o controle sem dano. | 🟢 |
| `_reversa_sdd/sdd/bancada.md#6-requisitos-funcionais` | A bancada já tem subcomandos, códigos de saída e a confirmação digitada da referência (`GRAVAR`). | 🟢 |
| `_reversa_sdd/personas.md#persona-2-o-criador` | O criador autoriza a gravação, escolhe o iagOS no boot e fotografa a tela. | 🟡 |

## 3. Personas e cenários de uso

| Persona | Objetivo | Cenário-chave |
|---------|----------|---------------|
| O criador | Ver o iagOS ligar no Vaio sem pôr o Ubuntu em risco. | Lê o quadro de confirmação, digita `INSTALAR`, segue o roteiro impresso e fotografa a tela. |
| O criador | Desfazer a instalação quando quiser. | Roda `vaio remover`, digita `REMOVER` e vê a partição voltar ao que era. |
| O agente desenvolvedor | Preparar a instalação e provar que nada mais mudou. | Roda `vaio investigar`, lê o relatório e, depois da confirmação do criador, confere «0 diferenças». |
| O agente desenvolvedor | Testar a ferramenta sem tocar o disco real. | Roda os três subcomandos numa pasta de ensaio, a cada mudança de código. |

## 4. Regras de negócio novas ou alteradas

Todas as regras são novas; não há regra anterior a citar.

1. **RN-01:** A ferramenta só grava dentro de `\EFI\iagOS\` da partição EFI interna. As pastas `\EFI\ubuntu\` e `\EFI\BOOT\` e a NVRAM são apenas lidas. 🟡
   - Origem: `_reversa_sdd/sdd/instalacao-no-vaio.md#4-non-goals-fora-do-escopo` (NG-01), decisão 0008.
   - Tipo: nova
2. **RN-02:** O disco é reconhecido pelo UUID do sistema de arquivos (`4599-11D6`) e pelo PTUUID da tabela de partições (`2356be1a-4d26-468a-ab46-af771cd19f2e`), nunca pelo nome do dispositivo. Se um dos dois não conferir, nada é gravado. 🟡
   - Origem: `_reversa_sdd/sdd/instalacao-no-vaio.md#6-requisitos-funcionais` (RF-02).
   - Tipo: nova
3. **RN-03:** Toda gravação é precedida do quadro de confirmação e da palavra exata digitada: `INSTALAR` para instalar, `REMOVER` para remover. A confirmação vale para aquela gravação e não para as seguintes. 🟡
   - Origem: `_reversa_sdd/sdd/instalacao-no-vaio.md#12-segurança-e-privacidade`, regra 4 do `AGENTS.md`.
   - Tipo: nova
4. **RN-04:** Toda gravação é cercada por duas fotografias da partição e da NVRAM, uma antes e outra depois. Qualquer diferença fora de `\EFI\iagOS\` é falha, e a ferramenta não tenta corrigi-la sozinha. 🟡
   - Origem: `_reversa_sdd/sdd/instalacao-no-vaio.md#6-requisitos-funcionais` (RF-04, RF-06).
   - Tipo: nova
5. **RN-05:** Só se instala o que acabou de ligar com sucesso na máquina virtual, no mesmo comando. 🟡
   - Origem: `_reversa_sdd/sdd/instalacao-no-vaio.md#13-plano-de-rollout`.
   - Tipo: nova
6. **RN-06:** A senha do sudo (o comando que dá poder de administrador) nunca aparece em linha de comando, em arquivo do projeto, em `target/` nem na saída. Só os comandos de gravação recebem poder de administrador. 🟡
   - Origem: `_reversa_sdd/sdd/instalacao-no-vaio.md#6-requisitos-funcionais` (RF-09).
   - Tipo: nova
7. **RN-07:** No ensaio, a ferramenta nunca pede poder de administrador e só aceita uma pasta dentro de `target/` ou da pasta temporária do sistema. 🟡
   - Origem: decisão da entrevista desta execução (a ferramenta é testada numa pasta de ensaio); `_reversa_sdd/sdd/bancada.md#7-requisitos-não-funcionais` (RNF-04).
   - Tipo: nova

## 5. Requisitos Funcionais

Os requisitos da especificação são citados entre parênteses com o prefixo IV (instalacao-no-vaio). O detalhe normativo continua na especificação.

| ID | Requisito | Prioridade | Critério de aceite | Confidência |
|----|-----------|------------|--------------------|-------------|
| RF-01 | A bancada deve oferecer `cargo bancada vaio investigar`, só de leitura, que grava em `target/bancada/vaio/investigacao.txt` a identidade do disco e da partição, o espaço livre, a lista dos arquivos da partição EFI com seus hashes SHA-256, as entradas da NVRAM, a versão do firmware, o estado do Secure Boot e se `\EFI\iagOS\` já existe (IV RF-01). | Must | O relatório existe com todas essas seções, e a fotografia da partição tirada antes do comando é igual à tirada depois. | 🟡 |
| RF-02 | A ferramenta deve localizar a partição EFI pelo ponto de montagem `/boot/efi` e conferir o UUID `4599-11D6` e o PTUUID `2356be1a-4d26-468a-ab46-af771cd19f2e`. Se um deles não conferir, `instalar` e `remover` devem recusar, dizendo o valor esperado e o encontrado (IV RF-02, EC-02). | Must | Com uma identidade diferente da esperada, a ferramenta recusa, explica e não grava. | 🟡 |
| RF-03 | `cargo bancada vaio instalar` deve mostrar, antes de gravar, o modelo e o tamanho do disco, a partição, o ponto de montagem, os dois arquivos de origem com tamanho e hash, e os comandos exatos de gravação, e só prosseguir se a resposta digitada for a palavra `INSTALAR` (IV RF-03). | Must | Qualquer outra resposta, inclusive vazia, encerra sem gravar, com a partição igual à de antes. | 🟡 |
| RF-04 | Depois da confirmação e antes da cópia, a ferramenta deve gravar a fotografia de antes: o hash de cada arquivo da partição fora de `\EFI\iagOS\` e a listagem da NVRAM (IV RF-04). | Must | `antes.txt` existe na pasta de resultados antes do primeiro comando de gravação. | 🟡 |
| RF-05 | A cópia deve gravar só `\EFI\iagOS\iagos.efi` e `\EFI\iagOS\nucleo.elf`, criando a pasta se faltar, forçar a descarga dos dados para o disco e conferir o hash de cada arquivo gravado contra o da origem (IV RF-05, EC-06). | Must | Os dois hashes lidos da partição são iguais aos da origem; se algum diferir, a ferramenta falha e diz qual. | 🟡 |
| RF-06 | Depois da cópia, a ferramenta deve gravar a fotografia de depois, compará-la com a de antes e, havendo diferença em arquivo fora de `\EFI\iagOS\` ou na NVRAM, falhar com a lista das diferenças e a orientação de não reiniciar (IV RF-06, EC-05). | Must | Na instalação normal a saída diz «0 diferenças»; com um arquivo alterado, criado ou apagado fora da pasta, ou com a NVRAM alterada, a lista nomeia cada diferença e o código de saída é 1. | 🟡 |
| RF-07 | `cargo bancada vaio remover` deve apagar só a pasta `\EFI\iagOS\`, com a palavra `REMOVER` e as mesmas fotografias de antes e depois. Sem a pasta, deve informar que não há o que remover (IV RF-07). | Must | Depois de instalar e remover, a lista de arquivos e hashes da partição é igual à de antes da instalação. | 🟡 |
| RF-08 | Ao fim da instalação, a ferramenta deve imprimir e gravar em `roteiro.txt` o roteiro do teste do criador: como chegar ao iagOS no boot, o que fotografar, como voltar ao Ubuntu e o que fazer se aparecer uma mensagem de falha (IV RF-08). | Must | O roteiro aparece no fim da saída e no arquivo, com o caminho de boot da premissa da seção 10. | 🟡 |
| RF-09 | Só os comandos de gravação devem rodar com poder de administrador. A ferramenta deve usar a autorização já aberta no terminal ou, se informada, a forma combinada nas notas do usuário, sem ler nem repetir a senha. Sem nenhuma das duas, deve parar antes de gravar e listar os comandos, um por linha (IV RF-09, EC-07). | Must | Nenhuma senha aparece na saída, em `target/` nem nos argumentos dos comandos; sem autorização, a saída traz os comandos, um por linha, e nada é gravado. | 🟡 |
| RF-10 | A ferramenta deve recusar a instalação, antes de pedir a confirmação, se a partição não estiver montada em `/boot/efi`, mostrando o comando de montagem, ou se houver menos de 2 MiB livres (IV EC-01, EC-03). | Must | Cada caso recusa com a explicação e sem gravar. | 🟡 |
| RF-11 | Se `\EFI\iagOS\` já existir, o quadro de confirmação deve mostrar o hash de cada arquivo instalado ao lado do novo e pedir a mesma palavra para substituir (IV EC-04). | Must | O quadro mostra os dois hashes de cada arquivo; depois da confirmação, os arquivos na partição são os novos. | 🟡 |
| RF-12 | Os três subcomandos devem aceitar o modo de ensaio, em que uma pasta indicada faz o papel da partição EFI. No ensaio a ferramenta roda o mesmo fluxo, marca toda a saída com `ENSAIO`, grava os resultados numa pasta separada e nunca pede poder de administrador. | Must | Um ensaio completo (investigar, instalar, remover) passa sem tocar em nada fora da pasta de ensaio e de `target/`; uma pasta de ensaio fora de `target/` e da pasta temporária é recusada. | 🟡 |
| RF-13 | `vaio instalar` deve ligar o iagOS na máquina virtual antes de mostrar o quadro e só prosseguir com veredito de sucesso, instalando exatamente os arquivos que acabaram de ligar (IV seção 13). | Must | Com o boot na máquina virtual falhando, a instalação encerra antes do quadro, com o veredito da máquina virtual. | 🟡 |
| RF-14 | O agente deve registrar no `ESTADO.md` o resultado do teste real, com a foto do criador descrita, e fechar o marco 1 só com a foto mostrando «iagOS» e o Ubuntu ligando depois (IV RF-10). | Won't (nesta entrega) | Fica para o passo do criador, depois da instalação real. | 🟡 |

## 6. Requisitos Não Funcionais

| Tipo | Requisito | Evidência ou justificativa | Confidência |
|------|-----------|----------------------------|-------------|
| Segurança do disco | 0 escritas fora de `\EFI\iagOS\`; 0 entradas de NVRAM alteradas. | IV RNF-01; `_reversa_sdd/sdd/instalacao-no-vaio.md#3-goals-objetivos`. | 🟡 |
| Reversibilidade | Remoção completa com 1 comando. | IV RNF-02. | 🟡 |
| Rastreabilidade | 100% das gravações precedidas de fotografia e de confirmação; os arquivos `antes.txt`, `depois.txt` e `roteiro.txt` ficam na pasta de resultados. | IV RNF-03; regra 4 do `AGENTS.md`. | 🟡 |
| Privacidade | A senha de administrador nunca é lida pela ferramenta nem escrita em lugar algum. | IV seção 12. | 🟡 |
| Resistência a queda de energia | Os arquivos do Ubuntu nunca são abertos para escrita; uma cópia interrompida é detectada pelo hash na execução seguinte. | IV EC-06; o Vaio não tem bateria utilizável. | 🟡 |
| Isolamento | Nenhuma biblioteca externa nova; os programas do sistema são chamados num módulo de fronteira. | Decisão 0009. | 🟡 |
| Desempenho | A fotografia da partição leva até 10 s (hoje ela tem 8 arquivos e cerca de 6 MiB). | Medida de 2026-11-30, só leitura. | 🟢 |
| Observabilidade | Cada etapa imprime uma linha (`fotografando`, `copiando`, `conferindo`), e a última linha da saída é a do veredito. | IV seção 8; convenção da bancada. | 🟡 |

## 7. Critérios de Aceitação

```gherkin
Cenário: Investigação só de leitura (RF-01)
  Dado a partição EFI interna montada em /boot/efi
  Quando o agente roda "cargo bancada vaio investigar"
  Então target/bancada/vaio/investigacao.txt traz a identidade do disco, os arquivos com hash, a NVRAM, o firmware e o Secure Boot
  E a lista de arquivos e hashes da partição é igual à de antes do comando

Cenário: Instalação confirmada no ensaio (RF-03 a RF-06, RF-08, RF-12, RF-13)
  Dado uma pasta de ensaio com as pastas EFI/ubuntu e EFI/BOOT preenchidas
  E o iagOS ligando com sucesso na máquina virtual
  Quando o agente roda "cargo bancada vaio instalar" no modo de ensaio e responde "INSTALAR"
  Então EFI/iagOS/iagos.efi e EFI/iagOS/nucleo.elf existem com os hashes da origem
  E a saída diz "0 diferenças" e traz o roteiro do teste
  E antes.txt, depois.txt e roteiro.txt existem na pasta de resultados do ensaio
  E o código de saída é 0

Cenário: Resposta diferente não grava (RF-03)
  Dado a mesma pasta de ensaio
  Quando o agente roda a instalação e responde "sim", "instalar" ou nada
  Então a pasta EFI/iagOS não é criada
  E a lista de arquivos e hashes da pasta de ensaio não muda

Cenário: Identidade diferente é recusada (RF-02)
  Dado uma partição cujo UUID ou PTUUID difere do esperado
  Quando a ferramenta confere a identidade
  Então ela recusa, mostra o valor esperado e o encontrado, e não grava

Cenário: Partição não montada ou sem espaço (RF-10)
  Dado /boot/efi sem partição montada, ou com menos de 2 MiB livres
  Quando o agente roda "cargo bancada vaio instalar"
  Então a ferramenta recusa antes de pedir a confirmação e explica o motivo

Cenário: Diferença fora da pasta do iagOS é acusada (RF-06)
  Dado uma fotografia de antes e outra de depois
  E um arquivo de EFI/ubuntu alterado, criado ou apagado entre as duas, ou a NVRAM alterada
  Quando a ferramenta compara as fotografias
  Então ela lista cada diferença, orienta a não reiniciar e sai com código 1

Cenário: Hash da cópia não confere (RF-05)
  Dado um arquivo gravado em EFI/iagOS com conteúdo diferente do da origem
  Quando a ferramenta confere a cópia
  Então ela falha e nomeia o arquivo

Cenário: Instalação por cima de outra (RF-11)
  Dado EFI/iagOS já existente com arquivos antigos
  Quando o agente roda a instalação
  Então o quadro mostra o hash antigo e o novo de cada arquivo
  E, com "INSTALAR", os arquivos passam a ser os novos

Cenário: Remoção (RF-07)
  Dado uma pasta de ensaio com o iagOS instalado
  Quando o agente roda "cargo bancada vaio remover" e responde "REMOVER"
  Então a pasta EFI/iagOS deixa de existir
  E a lista de arquivos e hashes é igual à de antes da instalação

Cenário: Nada a remover (RF-07)
  Dado uma pasta de ensaio sem EFI/iagOS
  Quando o agente roda "cargo bancada vaio remover"
  Então a ferramenta informa que não há o que remover e não pede confirmação

Cenário: Sem autorização de administrador (RF-09)
  Dado o modo real, sem autorização aberta e sem a forma combinada informada
  Quando a ferramenta prepara os comandos de gravação
  Então ela para antes de gravar e imprime os comandos, um por linha
  E nenhuma senha aparece na saída nem nos argumentos

Cenário: Pasta de ensaio fora do lugar permitido (RF-12)
  Dado o caminho /boot/efi, ou outra pasta fora de target/ e da pasta temporária
  Quando o agente o indica como pasta de ensaio
  Então a ferramenta recusa e não grava

Cenário: Máquina virtual falha antes da instalação (RF-13)
  Dado o iagOS sem ligar na máquina virtual
  Quando o agente roda "cargo bancada vaio instalar"
  Então a ferramenta encerra antes do quadro de confirmação, com o veredito da máquina virtual
```

## 8. Prioridade MoSCoW

| Item | MoSCoW | Justificativa |
|------|--------|---------------|
| RF-01, RF-02 | Must | Sem saber onde está e o que há na partição, nenhuma gravação é segura. |
| RF-03 a RF-06 | Must | São a confirmação e a prova por hash que a regra 4 do `AGENTS.md` exige. |
| RF-07 | Must | Sem desfazer, o teste real não é reversível. |
| RF-08 | Must | O criador faz o teste sozinho, longe do agente: o Vaio está reiniciando. |
| RF-09 a RF-11 | Must | Protegem a senha e evitam gravar em situação errada. |
| RF-12 | Must | É o único modo de provar a ferramenta sem gravar no disco real. |
| RF-13 | Must | Evita levar ao disco um iagOS que não liga. |
| RF-14 | Won't (nesta entrega) | Depende do boot real, que é passo do criador. |
| RNF de desempenho | Could | A partição é pequena; o limite só serve de alarme. |

## 9. Esclarecimentos

> Nenhuma sessão de dúvidas registrada ainda. Rode `/reversa-clarify` quando houver `[DÚVIDA]` pendente.

Nota do modo autônomo: o usuário escolheu «não parar». O clarify não roda; cada `[DÚVIDA]` da seção 10 vira premissa explícita no `roadmap.md` e fica registrada em `questions.md`.

## 10. Lacunas

- 🔴 [DÚVIDA] Como o criador lança `\EFI\iagOS\iagos.efi` no Vaio: pelo menu do firmware, por uma entrada nova no GRUB ou por um registro novo na NVRAM? (`_reversa_sdd/sdd/instalacao-no-vaio.md#14-open-questions`, OQ-01)
- 🔴 [DÚVIDA] Como se abre o menu de boot do firmware Sony R0220DD: botão ASSIST, F11 ou F12? (`_reversa_sdd/sdd/instalacao-no-vaio.md#14-open-questions`, OQ-02)

Premissa herdada da feature 001, ainda sem prova: o endereço 0x200000 está livre no firmware do Vaio (`_reversa_forward/001-liga-na-maquina-virtual/questions.md`, P-02). Só o boot real responde.

## 11. Histórico de alterações

| Data | Alteração | Autor |
|------|-----------|-------|
| 2026-11-30 | Versão inicial gerada por `/reversa-requirements`, em execução autônoma | reversa |

## Pendências de Qualidade

- Q-018 (nome de biblioteca ou produto no documento): o documento cita `cargo`, sudo, GRUB, UEFI e Ubuntu. São partes do ambiente fixadas pelas decisões 0005, 0006 e 0008, e os nomes dos comandos fazem parte do comportamento observável. Mantidos de propósito.
- Q-011 e Q-019: não se aplicam. Não há `domain.md` (projeto novo) nem `.reversa/principles.md`.
- Q-010: o RF-14 não tem cenário, por estar fora desta entrega.
