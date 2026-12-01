# Roadmap: o iagOS liga na máquina virtual

> Identificador: `001-liga-na-maquina-virtual`
> Data: `2026-11-30`
> Requirements: `_reversa_forward/001-liga-na-maquina-virtual/requirements.md`
> Confidência: 🟢 CONFIRMADO, 🟡 INFERIDO, 🔴 LACUNA

> **Aviso:** este plano foi gerado em execução autônoma, no modo «não parar». As duas `[DÚVIDA]` do requirements não foram esclarecidas; viraram as premissas da seção 4 e estão em `questions.md`, para revisão do usuário.

## 1. Resumo da abordagem

Projeto novo: não há arquitetura anterior, então o delta é a criação de quatro componentes, um por especificação. O repositório vira um workspace do Cargo com quatro pacotes: `passagem` (o contrato, só `core`), `carregador` (aplicativo UEFI), `nucleo` (ELF `no_std`) e `bancada` (ferramenta do computador de desenvolvimento). O carregador usa a biblioteca `uefi` confinada a um módulo de fronteira; o leitor de ELF, a tradução do mapa de memória e a pintura do fundo são código próprio e puro, testável no computador de desenvolvimento. O núcleo é ligado em endereço físico fixo e roda com as tabelas de páginas que o firmware deixou (mapeamento de identidade). A bancada compila os dois alvos, monta a partição EFI como pasta, liga o QEMU sem janela, acompanha o diário, tira a foto pelo monitor e grava o veredito. A lógica que não depende de hardware fica em bibliotecas dos próprios pacotes, para que `cargo test` rode no computador de desenvolvimento.

## 2. Princípios aplicados

Não existe `.reversa/principles.md`. No lugar, valem as regras do `AGENTS.md` e as decisões registradas.

| Princípio | Como a feature se relaciona | Status |
|-----------|------------------------------|--------|
| Decisão 0003: tudo em Rust, projeto original | Os quatro pacotes são Rust; nenhum código do Linux é reaproveitado. | respeita |
| Decisão 0005: olhos do agente na máquina virtual | A bancada implementa diário, foto e veredito; o QEMU roda sem janela. | respeita |
| Decisão 0008: SSD portátil fora do projeto | Nenhum fluxo o menciona nem o toca. | respeita |
| Decisão 0009: bibliotecas sem acoplamento | `uefi`, `png` e `ctrlc` ficam cada uma num módulo de fronteira. | respeita |
| `AGENTS.md`, regra 4: discos reais | A feature não grava em disco real; a bancada só escreve em `target/`. | respeita |

## 3. Decisões técnicas

| ID | Decisão | Justificativa | Alternativas descartadas | Confidência |
|----|---------|----------------|--------------------------|-------------|
| D-01 | Workspace do Cargo na raiz com os pacotes `passagem`, `carregador`, `nucleo` e `bancada`; `default-members` com os que compilam no computador de desenvolvimento. | Um repositório, um `Cargo.lock`, e `cargo test` na raiz funciona. | Repositórios separados; um pacote só com vários binários. | 🟡 |
| D-02 | A passagem de boot é um pacote próprio (`passagem`), dependência do carregador e do núcleo. Resolve a OQ-01 da especificação. | Uma única definição compilada nos dois lados; impossível divergir. | Arquivo incluído com `include!` nos dois binários. | 🟡 |
| D-03 | Leitor de ELF próprio, em `carregador/src/elf.rs`. Resolve a OQ-02 do carregador. | São cerca de 150 linhas, só `core`, testáveis; evita uma dependência. | Biblioteca `elf` ou `goblin` isolada. | 🟡 |
| D-04 | Biblioteca `uefi` 0.41 (MIT ou Apache-2.0) só em `carregador/src/firmware.rs`. A saída dos serviços de boot usa a tabela crua do firmware, para controlar as 3 tentativas. | A função pronta da biblioteca reinicia a máquina em falha e não informa as tentativas, o que contraria o RF-07. | Ligações próprias para todo o UEFI (mais código para o mesmo resultado). | 🟡 |
| D-05 | Núcleo ligado no endereço físico fixo 0x200000 (2 MiB), não relocável, por roteiro de ligação próprio. O carregador reserva de uma vez a faixa de todos os segmentos. | É o que a especificação descreve; a faixa de 1 a 8 MiB costuma ser memória livre no OVMF. A falha `endereco-do-nucleo-ocupado` cobre o caso contrário. | Núcleo relocável; paginação própria no carregador com núcleo na metade alta. | 🟡 |
| D-06 | Núcleo e pilha são reservados como memória do carregador e reclassificados como `Nucleo` e `PilhaNucleo` por sobreposição de faixas na passagem. | Tipos de memória personalizados do UEFI falham em firmwares antigos. | Tipos personalizados acima de 0x80000000. | 🟡 |
| D-07 | Fonte desenhada pelo agente numa grade de 5×7, expandida em tempo de compilação para a célula de 8×16 (altura dobrada, traço vertical engrossado). | 95 desenhos curtos e revisáveis no código; nenhum arquivo de fonte de terceiros. | Tabela de 1520 bytes escrita à mão; fonte de domínio público. | 🟡 |
| D-08 | A partição EFI entra no QEMU como disco `virtio-blk` somente de leitura sobre uma pasta (`fat:`). | Investigado: o disco IDE padrão recusa somente leitura («Block node is read-only»); o `virtio-blk` aceita e o OVMF dá boot nele. | Disco IDE gravável; imagem de disco gerada a cada execução. | 🟢 |
| D-09 | Foto pelo comando `screendump` do monitor (QMP), já em PNG. Comparação pixel a pixel depois de decodificar com a biblioteca `png` 0.18, em `bancada/src/imagem.rs`. Referência em `bancada/referencia/tela-1280x800.png`. | Investigado no QEMU 10.2.1: `screendump` com `format=png` grava PNG de 1280×800, a resolução padrão do OVMF. Resolve as OQ-01 e OQ-02 da bancada. | Foto em PPM convertida por código próprio; comparar os bytes do arquivo. | 🟢 |
| D-10 | Sinais de interrupção tratados com a biblioteca `ctrlc` 3 (com SIGTERM), em `bancada/src/sinais.rs`. | A biblioteca padrão do Rust não trata sinais. | Chamadas diretas ao sistema com `libc`. | 🟡 |
| D-11 | QMP e `veredito.json` com JSON escrito e lido por código próprio mínimo. | Os comandos são fixos e a resposta só precisa distinguir `return` de `error`. | `serde` e `serde_json`. | 🟡 |
| D-12 | Modos de quebra do núcleo como `features` do Cargo (`quebra-panico`, `quebra-trava`); `sem-nucleo` é a bancada que omite o arquivo. | Escolha em tempo de compilação, ausente da compilação normal (RF-13). | Variável de ambiente lida em `build.rs`. | 🟡 |
| D-13 | Pasta de cada execução nomeada em UTC, com o número do processo: `target/bancada/<AAAA-MM-DDTHH-MM-SSZ>-<pid>/`. | Sem biblioteca de fuso horário; o número do processo isola execuções simultâneas. | Hora local com biblioteca externa. | 🟡 |
| D-14 | Depois da saída dos serviços de boot, o carregador escreve direto na COM1, com limite de tentativas por byte. | A saída de texto do firmware deixa de existir nesse ponto. | Ficar em silêncio até o núcleo. | 🟡 |

## 4. Premissas

| Premissa | Origem (`requirements.md` seção) | Risco se errada |
|----------|----------------------------------|-----------------|
| P-01: o agente desenha os 95 glifos e o criador os revisa depois, pela foto e pelo código. | Seção 10, primeira `[DÚVIDA]` | Baixo: trocar desenhos não muda a estrutura; a imagem de referência é regravada com `cargo bancada referencia`. |
| P-02: o endereço 0x200000 está livre no firmware do Vaio, como está no OVMF. | Seção 10, segunda `[DÚVIDA]` | Médio: no Vaio o carregador falharia com `endereco-do-nucleo-ocupado` (falha limpa, sem dano). A correção seria tornar o núcleo relocável, em feature própria. Só o teste real (feature 002) responde. |

## 5. Delta arquitetural

Não há `architecture.md` (projeto novo). Os componentes são os das especificações.

| Componente | Arquivo de origem | Tipo de mudança | Resumo |
|------------|-------------------|-----------------|--------|
| passagem-de-boot | `_reversa_sdd/sdd/passagem-de-boot.md` | componente-novo | Pacote `passagem`: estruturas `repr(C)`, construtor e validação. |
| carregador-uefi | `_reversa_sdd/sdd/carregador-uefi.md` | componente-novo | Pacote `carregador`: `firmware` (fronteira), `elf`, `memoria`, `video`, `serial`, `principal`. |
| nucleo-minimo | `_reversa_sdd/sdd/nucleo-minimo.md` | componente-novo | Pacote `nucleo`: `serial`, `tela`, `fonte`, `inicio`, tratador de pânico, roteiro de ligação. |
| bancada | `_reversa_sdd/sdd/bancada.md` | componente-novo | Pacote `bancada`: `ambiente`, `compilacao`, `esp`, `qemu`, `qmp`, `diario`, `imagem` (fronteira), `sinais` (fronteira), `veredito`. |
| Raiz do repositório | n/a | componente-novo | `Cargo.toml` do workspace, `.cargo/config.toml` (apelido `cargo bancada`), `rust-toolchain.toml`; `.gitignore` ganha `target/`. |

## 6. Delta no modelo de dados

- Resumo das mudanças: nascem as três estruturas da passagem de boot e o arquivo `veredito.json`. Não há dado persistente anterior nem migração.
- Detalhe completo em: `_reversa_forward/001-liga-na-maquina-virtual/data-delta.md`

## 7. Delta de contratos externos

Nenhum contrato externo (rede, fila, serviço). Os contratos internos (passagem de boot, linha de comando da bancada, `veredito.json`, marcas do diário) estão nas especificações e resumidos em `data-delta.md`. O diretório `interfaces/` foi omitido.

## 8. Plano de migração

n/a. Projeto novo, sem dado nem instalação anterior.

## 9. Riscos e mitigações

| Risco | Impacto | Probabilidade | Mitigação |
|-------|---------|---------------|-----------|
| A interface da biblioteca `uefi` 0.41 difere do que o plano supõe. | médio | médio | Ler o código-fonte baixado antes de escrever o módulo de fronteira; o módulo é o único ponto a ajustar. |
| O ciclo passa de 30 s por emulação. | médio | médio | Medir `duracao_ms` e `boot_ms` no veredito; compilação incremental; se estourar, registrar e propor ajuste (não invalida o marco). |
| O vídeo deixa de funcionar depois da saída dos serviços de boot. | alto | baixo | A foto de referência prova na máquina virtual; o carregador pinta o fundo antes de sair. |
| Falso positivo da bancada. | alto | baixo | `testar-falhas` com três boots quebrados; marca de sucesso em ponto único. |
| QEMU órfão depois de interrupção. | médio | médio | Encerramento pelo monitor, espera de 2 s, `kill`; tratador de sinais; teste com 10 execuções. |
| Baixar bibliotecas exige rede. | baixo | baixo | A ação A-02 pede o download explicitamente; `Cargo.lock` versionado. |

## 10. Critério de pronto

- [ ] Todas as ações do `actions.md` marcadas `[X]`
- [ ] `cargo test` passa no computador de desenvolvimento
- [ ] `cargo bancada ligar` devolve `VEREDITO: sucesso` 10 vezes seguidas, sem processo órfão
- [ ] `cargo bancada testar-falhas` termina com código 0
- [ ] `grep -rn "uefi::" carregador/src` só encontra `firmware.rs`
- [ ] `regression-watch.md` gerado
- [ ] `cross-check.md`: não executado (etapas opcionais desligadas na entrevista)

## 11. Histórico de alterações

| Data | Alteração | Autor |
|------|-----------|-------|
| 2026-11-30 | Versão inicial gerada por `/reversa-plan`, em execução autônoma | reversa |
