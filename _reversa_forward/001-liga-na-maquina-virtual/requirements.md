# Requirements: o iagOS liga na máquina virtual

> Identificador: `001-liga-na-maquina-virtual`
> Data: `2026-11-30`
> Pasta da extração reversa: `_reversa_sdd/`
> Confidência: 🟢 CONFIRMADO, 🟡 INFERIDO, 🔴 LACUNA / DÚVIDA

Projeto novo (greenfield): não há legado. As fontes são o PRD e as especificações do marco 1, todas com selo 🟡 PLANEJADO. Por isso nenhum item deste documento é 🟢.

## 1. Resumo executivo

Esta feature entrega o primeiro código do iagOS e o ciclo que o verifica. Um carregador próprio recebe o controle do firmware UEFI (a interface de firmware dos PCs atuais), carrega o núcleo e lhe entrega uma passagem de boot (o contrato de dados entre os dois). O núcleo escreve «iagOS» na tela e registra o boot no diário (o texto que o sistema envia pela porta serial). Uma ferramenta de bancada compila, liga a máquina virtual sem janela, lê o diário, fotografa a tela e devolve o veredito. Atende o agente desenvolvedor, que hoje trabalha às cegas, e prepara o teste no Vaio real (feature 002).

## 2. Contexto a partir do legado

Não há legado. As fontes abaixo são os artefatos do pipeline de projeto novo.

| Fonte | Trecho relevante | Confidência |
|-------|------------------|-------------|
| `_reversa_sdd/prd.md#1-problema` | Não existe código do iagOS rodando, e o agente não tem ciclo automático de compilar, ligar e conferir. | 🟡 |
| `_reversa_sdd/prd.md#3-métricas-de-sucesso` | Ciclo de até 30 s por emulação, 10 de 10 boots com sucesso, 100% das quebras propositais acusadas. | 🟡 |
| `_reversa_sdd/prd.md#4-escopo-in` | Carregador próprio sobre UEFI, núcleo mínimo, passagem de boot própria, fonte própria, marcas no diário, bancada de um comando, teste de falso positivo. | 🟡 |
| `_reversa_sdd/prd.md#5-não-objetivos-out` | Sem gerência de memória, interrupções, drivers, disco, Secure Boot, NVRAM (a memória de configuração do firmware) nem outras arquiteturas. | 🟡 |
| `_reversa_sdd/prd.md#6-restrições` | Tudo em Rust, projeto original, x86_64, bibliotecas de terceiros só atrás de interface própria, sem custo, licença MIT. | 🟡 |
| `_reversa_sdd/prd.md#8-riscos` | Falso positivo, ciclo acima de 30 s, quadro de vídeo inutilizável depois da saída dos serviços de boot. | 🟡 |
| `_reversa_sdd/sdd/passagem-de-boot.md#6-requisitos-funcionais` | Contrato de layout fixo, com assinatura, versão, quadro de vídeo, mapa de memória e pilha. | 🟡 |
| `_reversa_sdd/sdd/carregador-uefi.md#6-requisitos-funcionais` | Localizar, validar e carregar o núcleo; obter o vídeo; sair dos serviços de boot; saltar; falhar com motivo. | 🟡 |
| `_reversa_sdd/sdd/nucleo-minimo.md#6-requisitos-funcionais` | Diário pela porta serial, tela com o nome, marca única de sucesso, pânico com marca de falha, modos de quebra. | 🟡 |
| `_reversa_sdd/sdd/bancada.md#6-requisitos-funcionais` | Subcomandos `ligar`, `testar-falhas` e `referencia`; veredito, foto, códigos de saída. | 🟡 |
| `_reversa_sdd/personas.md#persona-1-o-agente-desenvolvedor` | O agente enxerga pelo diário, pela foto da tela e por teclas enviadas por programa. | 🟡 |

## 3. Personas e cenários de uso

| Persona | Objetivo | Cenário-chave |
|---------|----------|---------------|
| O agente desenvolvedor | Saber, sem ajuda humana, se o boot continua funcionando depois de cada mudança. | Roda um comando, a cada alteração de código, e recebe veredito, diário e foto em até 30 s. |
| O agente desenvolvedor | Confiar que a verificação não aprova um boot quebrado. | Roda o teste de falhas e vê os três boots quebrados de propósito serem acusados. |
| O criador | Ver o iagOS existir e acompanhar o avanço. | Abre a foto da tela gravada pela bancada e vê «iagOS» no centro. |

## 4. Regras de negócio novas ou alteradas

Todas as regras são novas; não há regra anterior a citar.

1. **RN-01:** O núcleo só conhece tipos do iagOS. Nenhum tipo de biblioteca externa atravessa a passagem de boot. 🟡
   - Origem: `_reversa_sdd/sdd/passagem-de-boot.md#6-requisitos-funcionais` (RF-01), decisão 0009.
   - Tipo: nova
2. **RN-02:** Biblioteca de terceiros, quando usada, fica confinada a um módulo de fronteira do componente que a usa. Fora dele, só tipos do iagOS. 🟡
   - Origem: `_reversa_sdd/sdd/carregador-uefi.md#6-requisitos-funcionais` (RF-12), `_reversa_sdd/sdd/bancada.md#7-requisitos-não-funcionais` (RNF-03).
   - Tipo: nova
3. **RN-03:** A marca de sucesso `IAGOS:BOOT:OK` é emitida por um único ponto do código, no fim do caminho feliz. Toda falha emite `IAGOS:BOOT:FALHA:<motivo>`. 🟡
   - Origem: `_reversa_sdd/sdd/nucleo-minimo.md#6-requisitos-funcionais` (RF-07, RF-10).
   - Tipo: nova
4. **RN-04:** A bancada decide pela primeira marca completa que ler no diário, ou pelo tempo limite de 20 s. Ela nunca espera além disso. 🟡
   - Origem: `_reversa_sdd/sdd/bancada.md#6-requisitos-funcionais` (RF-05).
   - Tipo: nova
5. **RN-05:** Sucesso no diário não basta: a foto da tela precisa ser igual, pixel a pixel, à imagem de referência versionada. 🟡
   - Origem: `_reversa_sdd/sdd/bancada.md#6-requisitos-funcionais` (RF-06).
   - Tipo: nova
6. **RN-06:** A bancada não escreve fora de `target/` e da pasta temporária da execução, e nunca toca em disco real. O carregador não escreve em disco. 🟡
   - Origem: `_reversa_sdd/sdd/bancada.md#7-requisitos-não-funcionais` (RNF-04), `_reversa_sdd/sdd/carregador-uefi.md#7-requisitos-não-funcionais` (RNF-03).
   - Tipo: nova
7. **RN-07:** Carregador e núcleo de versões de contrato diferentes se recusam: o núcleo valida assinatura, versão e tamanho antes de usar qualquer outro campo. 🟡
   - Origem: `_reversa_sdd/sdd/passagem-de-boot.md#6-requisitos-funcionais` (RF-06).
   - Tipo: nova
8. **RN-08:** A imagem de referência só muda com confirmação digitada no terminal. 🟡
   - Origem: `_reversa_sdd/sdd/bancada.md#6-requisitos-funcionais` (RF-12).
   - Tipo: nova

## 5. Requisitos Funcionais

Cada requisito consolida requisitos das especificações, citados entre parênteses com o prefixo do módulo: PB (passagem-de-boot), CU (carregador-uefi), NM (nucleo-minimo) e BA (bancada). O detalhe normativo continua nas especificações.

| ID | Requisito | Prioridade | Critério de aceite | Confidência |
|----|-----------|------------|--------------------|-------------|
| RF-01 | A passagem de boot deve ter layout de memória fixo, começar por assinatura de 8 bytes (`IAGOSBOO`), versão 1 e tamanho, e descrever o quadro de vídeo, o mapa de memória com tipos do iagOS e a pilha do núcleo (PB RF-01 a RF-05). | Must | Testes unitários de layout e do construtor passam; a estrutura principal tem até 4096 bytes. | 🟡 |
| RF-02 | O núcleo deve validar assinatura, versão e tamanho da passagem antes de usá-la e, se algum não conferir, emitir a falha `passagem-invalida` e parar (PB RF-06). | Must | Teste unitário com assinatura, versão e tamanho errados devolve o erro de cada caso. | 🟡 |
| RF-03 | O carregador deve traduzir os tipos de memória do firmware para os tipos do iagOS numa tabela única, e a passagem deve ficar numa região marcada como `Carregador` (PB RF-07, RF-08). | Must | Teste unitário cobre todos os tipos de memória do UEFI 2.x. | 🟡 |
| RF-04 | O carregador deve ser um aplicativo UEFI para x86_64 chamado `iagos.efi` e anunciar `IAGOS:CARREGADOR:INICIO`, com a versão, pela saída de texto do firmware (CU RF-01, RF-02). | Must | A linha aparece no diário da máquina virtual. | 🟡 |
| RF-05 | O carregador deve localizar `nucleo.elf` na pasta de onde ele próprio foi lançado, validar que é um executável ELF de 64 bits para x86_64 e copiar seus segmentos para os endereços pedidos, zerando o que excede o conteúdo do arquivo (CU RF-03 a RF-05). | Must | O núcleo roda na máquina virtual; o validador recusa arquivo de 32 bits, de outra arquitetura e truncado. | 🟡 |
| RF-06 | O carregador deve obter o quadro de vídeo no modo que o firmware entregou, aceitar só os formatos de 32 bits `Rgb8` e `Bgr8`, e pintar o fundo com a cor do iagOS antes de sair dos serviços de boot (CU RF-06, RF-07). | Must | O diário registra resolução e formato; com o núcleo no modo `trava`, a foto mostra o fundo na cor do iagOS. | 🟡 |
| RF-07 | O carregador deve reservar 64 KiB de pilha, sair dos serviços de boot com até 3 tentativas, preencher a passagem e saltar para o núcleo pela convenção `sysv64` (CU RF-08 a RF-10). | Must | O núcleo recebe passagem válida, com pilha de 65536 bytes. | 🟡 |
| RF-08 | Em falha antes da saída dos serviços de boot, o carregador deve escrever `IAGOS:BOOT:FALHA:<motivo>`, esperar 10 s e devolver o controle ao firmware (CU RF-11). | Must | Sem `nucleo.elf`, o diário mostra `IAGOS:BOOT:FALHA:nucleo-ausente`. | 🟡 |
| RF-09 | O núcleo deve ser um executável ELF de 64 bits, sem biblioteca padrão, que inicializa a porta serial COM1 (115200 bauds, 8N1) e escreve `IAGOS:NUCLEO:INICIO`, `IAGOS:NUCLEO:VIDEO <largura>x<altura> <formato>` e `IAGOS:NUCLEO:MEMORIA <n> regioes <kib> KiB livres` (NM RF-01 a RF-03). | Must | As três linhas aparecem no diário, com valores maiores que zero. | 🟡 |
| RF-10 | O núcleo deve pintar a tela com a cor de fundo (RGB 0x10, 0x15, 0x21) e escrever «iagOS» centralizado, em cor clara (RGB 0xE7, 0xED, 0xF5), com fonte própria de 8×16 pixels ampliada 4 vezes, nos dois formatos de pixel e respeitando o passo de linha (NM RF-04 a RF-06). | Must | A foto da máquina virtual é igual à imagem de referência; testes unitários da fonte (95 glifos) e da escrita de pixel passam. | 🟡 |
| RF-11 | O núcleo deve escrever `IAGOS:BOOT:OK` como última linha do caminho feliz e entrar em espera (NM RF-07, RF-10). | Must | `IAGOS:BOOT:OK` é a última linha do diário e ocorre uma única vez no código-fonte do núcleo. | 🟡 |
| RF-12 | O tratador de pânico do núcleo deve escrever `IAGOS:BOOT:FALHA:panico` com mensagem e local, mostrar a mensagem na tela se houver vídeo, e parar (NM RF-08). | Must | No modo de quebra `panico`, o diário contém a marca de falha e nenhuma marca de sucesso. | 🟡 |
| RF-13 | O núcleo deve aceitar os modos de quebra `panico` e `trava`, escolhidos na compilação e ausentes da compilação normal (NM RF-09). | Must | A compilação normal não contém o código dos modos; a bancada consegue pedir cada um. | 🟡 |
| RF-14 | A bancada deve ser chamada por `cargo bancada <subcomando>`, conferir o ambiente antes de ligar e compilar carregador e núcleo, saindo com código 3 e a lista do que falta ou a saída do compilador (BA RF-01, RF-02, RF-13). | Must | `cargo bancada --help` lista os subcomandos; erro de sintaxe proposital dá código 3. | 🟡 |
| RF-15 | O subcomando `ligar` deve montar a partição EFI como pasta somente de leitura e ligar a máquina virtual sem janela, com 256 MiB, variáveis de firmware novas a cada execução, porta serial gravada em arquivo, sem rede e com monitor em soquete local (BA RF-03, RF-04, RF-14). | Must | O firmware lança o carregador sem ajuste manual; o veredito informa a aceleração usada. | 🟡 |
| RF-16 | A bancada deve decidir pela primeira condição: marca de sucesso, marca de falha ou 20 s sem marca (BA RF-05). | Must | Os três modos terminam cada um na sua condição. | 🟡 |
| RF-17 | A bancada deve fotografar a tela em toda execução e, no sucesso, comparar a foto com a referência, mudando o veredito para `tela-diferente` se houver diferença (BA RF-06, RF-07). | Must | Alterar a cor de fundo do núcleo produz `tela-diferente`. | 🟡 |
| RF-18 | A bancada deve encerrar a máquina virtual depois da decisão, matando o processo se ele não terminar em 2 s, inclusive quando interrompida pelo usuário (BA RF-08). | Must | Depois de 10 execuções seguidas não sobra processo da máquina virtual. | 🟡 |
| RF-19 | Cada execução deve gravar `diario.txt`, `tela.png` e `veredito.json` em `target/bancada/<data-hora>/`, atualizar o atalho `target/bancada/ultima`, imprimir a linha `VEREDITO: ...` e sair com 0, 1, 2 ou 3 (BA RF-09, RF-10). | Must | Os três arquivos existem; os códigos conferem nos três modos e na compilação quebrada. | 🟡 |
| RF-20 | O subcomando `testar-falhas` deve rodar os modos `panico`, `trava` e `sem-nucleo` e passar só se os vereditos forem falha `panico`, tempo esgotado e falha `nucleo-ausente` (BA RF-11). | Must | Termina com 0 no código correto e com 1 se algum modo for aceito como sucesso. | 🟡 |
| RF-21 | O subcomando `referencia` deve gravar a nova imagem de referência só depois de mostrar o caminho e receber confirmação (BA RF-12). | Should | Sem confirmação, o arquivo de referência não muda. | 🟡 |

## 6. Requisitos Não Funcionais

| Tipo | Requisito | Evidência ou justificativa | Confidência |
|------|-----------|----------------------------|-------------|
| Desempenho | `cargo bancada ligar` termina em até 30 s com compilação incremental, por emulação (sem aceleração de hardware). Carregador: até 3 s do início ao salto. Núcleo: até 2 s do salto à marca de sucesso. | `_reversa_sdd/prd.md#3-métricas-de-sucesso`; BA RNF-01, CU RNF-01, NM RNF-01. | 🟡 |
| Confiabilidade | 10 boots seguidos com sucesso; 100% dos boots quebrados de propósito acusados. | `_reversa_sdd/prd.md#3-métricas-de-sucesso`. | 🟡 |
| Determinismo | A mesma compilação gera a mesma imagem de tela, pixel a pixel, na mesma resolução. | NM RNF-03. | 🟡 |
| Tamanho | Carregador até 512 KiB e núcleo até 256 KiB, em modo de entrega (release). | CU RNF-02, NM RNF-02. | 🟡 |
| Isolamento | Passagem de boot e núcleo sem dependência além da biblioteca `core` da linguagem. Demais bibliotecas externas só em módulos de fronteira. | PB RNF-03, NM RNF-04, decisão 0009. | 🟡 |
| Segurança | Nenhuma escrita fora de `target/` e da pasta temporária; nenhuma escrita em disco pelo carregador; máquina virtual sem rede. | BA RNF-04, CU RNF-03. | 🟡 |
| Robustez | Nenhum processo órfão da máquina virtual depois de qualquer saída, inclusive Ctrl+C. | BA RNF-02. | 🟡 |
| Observabilidade | Toda etapa do boot deixa uma linha `IAGOS:` no diário; o veredito registra duração, tempo de boot, aceleração, modo de quebra e commit. | `_reversa_sdd/sdd/bancada.md#9-modelo-de-dados`. | 🟡 |
| Licença | Bibliotecas de terceiros com licença compatível com a MIT. | `_reversa_sdd/prd.md#6-restrições`. | 🟡 |

## 7. Critérios de Aceitação

```gherkin
Cenário: Boot com sucesso na máquina virtual (RF-01, RF-04 a RF-07, RF-09 a RF-11, RF-14 a RF-17, RF-19)
  Dado o código do iagOS no repositório e o ambiente conferido
  Quando o agente roda "cargo bancada ligar"
  Então o diário contém IAGOS:CARREGADOR:INICIO, IAGOS:NUCLEO:INICIO, IAGOS:NUCLEO:VIDEO e IAGOS:NUCLEO:MEMORIA
  E a última linha do diário é IAGOS:BOOT:OK
  E a foto da tela é igual à imagem de referência
  E o comando imprime "VEREDITO: sucesso" e sai com código 0 em até 30 s

Cenário: Dez boots seguidos (RF-15, RF-18)
  Dado o iagOS compilado
  Quando o agente roda "cargo bancada ligar" 10 vezes seguidas
  Então as 10 execuções saem com código 0
  E não sobra processo da máquina virtual

Cenário: Pânico é acusado (RF-12, RF-13, RF-16, RF-20)
  Dado o núcleo compilado no modo de quebra "panico"
  Quando a bancada liga a máquina virtual
  Então o diário contém IAGOS:BOOT:FALHA:panico e nenhuma IAGOS:BOOT:OK
  E o veredito é "falha panico", com código 1

Cenário: Travamento é acusado pelo tempo limite (RF-06, RF-13, RF-16, RF-20)
  Dado o núcleo compilado no modo de quebra "trava"
  Quando a bancada liga a máquina virtual
  Então nenhuma marca aparece em 20 s
  E o veredito é "tempo-esgotado", com código 2
  E a foto mostra o fundo na cor do iagOS

Cenário: Núcleo ausente é acusado (RF-08, RF-20)
  Dado a pasta da partição EFI sem nucleo.elf
  Quando a bancada liga a máquina virtual
  Então o diário contém IAGOS:BOOT:FALHA:nucleo-ausente
  E o veredito é "falha nucleo-ausente", com código 1

Cenário: Passagem inválida é recusada (RF-02, RF-03)
  Dado uma passagem com assinatura, versão ou tamanho errados
  Quando a função de validação é chamada
  Então ela devolve o erro correspondente e nenhum outro campo é lido

Cenário: Tela diferente da referência (RF-10, RF-17)
  Dado a cor de fundo do núcleo alterada
  Quando o agente roda "cargo bancada ligar"
  Então o veredito é "falha tela-diferente", com código 1

Cenário: Ambiente incompleto ou compilação quebrada (RF-14)
  Dado um arquivo do firmware da máquina virtual ausente, ou um erro de sintaxe no núcleo
  Quando o agente roda "cargo bancada ligar"
  Então o comando sai com código 3 e nomeia o que falta ou mostra a saída do compilador

Cenário: Referência sem confirmação (RF-21)
  Dado uma imagem de referência existente
  Quando o agente roda "cargo bancada referencia" e não confirma
  Então o arquivo de referência não muda
```

## 8. Prioridade MoSCoW

| Item | MoSCoW | Justificativa |
|------|--------|---------------|
| RF-01 a RF-03 | Must | Sem o contrato, o núcleo dependeria de biblioteca externa (decisão 0009). |
| RF-04 a RF-08 | Must | Sem carregador não há boot. O fundo pintado (parte do RF-06) é Should na especificação, mas é a única prova de vida no modo `trava`. |
| RF-09 a RF-13 | Must | É o resultado visível do marco e a base do teste de falso positivo. |
| RF-14 a RF-20 | Must | São os olhos do agente (decisão 0005); sem eles não há verificação automática. |
| RF-21 | Should | A referência pode ser gravada à mão na primeira vez; o subcomando evita erro. |
| RNF de desempenho | Should | O alvo de 30 s depende da emulação sem aceleração; estourar não invalida o marco, mas atrasa cada ciclo. |
| RNF de isolamento e de segurança | Must | Decorrem das decisões 0009 e 0008 e da regra 4 do `AGENTS.md`. |
| Uso de aceleração quando houver (parte do RF-15) | Could | Hoje a virtualização está desligada na BIOS do Vaio. |
| Teste no hardware real | Won't (nesta feature) | Fica na feature 002, instalação no Vaio. |

## 9. Esclarecimentos

> Nenhuma sessão de dúvidas registrada ainda. Rode `/reversa-clarify` quando houver `[DÚVIDA]` pendente.

Nota do modo autônomo: o usuário escolheu «não parar». O clarify não roda; cada `[DÚVIDA]` da seção 10 vira premissa explícita no `roadmap.md` e fica registrada em `questions.md`.

## 10. Lacunas

- 🔴 [DÚVIDA] Quem desenha os 95 glifos da fonte: o agente, com revisão do criador, ou o criador quer desenhar algum? (`_reversa_sdd/sdd/nucleo-minimo.md#14-open-questions`, OQ-01)
- 🔴 [DÚVIDA] O endereço físico de carga do núcleo fica livre também no firmware do Vaio? Na máquina virtual o plano investiga; no Vaio só o teste real responde. (`_reversa_sdd/sdd/carregador-uefi.md#14-open-questions`, OQ-01)

As demais questões em aberto das especificações são técnicas e têm o agente como dono; o plano as resolve por investigação: módulo compartilhado como crate ou arquivo incluído (PB OQ-01), leitor de ELF próprio ou crate (CU OQ-02), resolução padrão do vídeo do firmware da máquina virtual (BA OQ-01) e formato da foto do monitor (BA OQ-02).

## 11. Histórico de alterações

| Data | Alteração | Autor |
|------|-----------|-------|
| 2026-11-30 | Versão inicial gerada por `/reversa-requirements`, em execução autônoma | reversa |

## Pendências de Qualidade

- Q-018 (nome de biblioteca ou produto no documento): o documento cita `cargo`, UEFI e ELF. São restrições fixadas pelas decisões 0003 e 0005 e pelo PRD, e os nomes dos comandos fazem parte do comportamento observável. Mantidos de propósito.
- Q-011 e Q-019: não se aplicam. Não há `domain.md` (projeto novo) nem `.reversa/principles.md`.
