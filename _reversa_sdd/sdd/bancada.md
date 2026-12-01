# Spec: bancada

**Versão:** 1.0
**Status:** Rascunho
**Autor:** reversa-spec-sdd
**Data:** 2026-11-30
**Reviewers:** iago

> Selo 🟡 PLANEJADO em todos os itens. Fonte: `_reversa_sdd/prd.md`, `personas.md` (jornada da persona 1), decisões 0005 e 0008.

---

## 1. Resumo

🟡 A bancada é a ferramenta de linha de comando, escrita em Rust, que dá ao agente os olhos sobre o iagOS. Com um comando só, ela compila o carregador e o núcleo, monta a partição EFI da máquina virtual, liga o QEMU sem janela, grava o diário, tira a foto da tela, aplica o tempo limite e devolve um veredito legível por programa. Ela também roda o teste de falso positivo.

---

## 2. Contexto e Motivação

**Problema:**
🟡 Sem um ciclo automático, o agente trabalha às cegas e depende de o criador olhar a tela a cada tentativa. A verificação precisa ser rápida, repetível e incapaz de declarar sucesso quando o boot quebrou.

**Evidências:**
🟡 Decisão 0005, item 4: diário, foto da tela e mãos. PRD, métricas 1 a 3.

**Por que agora:**
🟡 É o que torna possível desenvolver o carregador e o núcleo com segurança. Ela vem junto com eles, não depois.

---

## 3. Goals (Objetivos)

- [ ] 🟡 G-01: Um comando que leva do código ao veredito em até 30 s, por emulação, sem VT-x.
- [ ] 🟡 G-02: Veredito sem falso positivo: o boot quebrado de propósito sempre é acusado.
- [ ] 🟡 G-03: Diário, foto e veredito gravados por execução, para o agente ler e para comparar execuções.

**Métricas de sucesso:**
| Métrica | Baseline atual | Target | Prazo |
|---------|---------------|--------|-------|
| 🟡 Duração de `ligar` com o código já compilado uma vez (só recompilação incremental) | não existe | ≤ 30 s | fechamento do marco 1 |
| 🟡 Execuções seguidas de `ligar` com veredito de sucesso | 0 | 10 de 10 (100%) | fechamento do marco 1 |
| 🟡 Modos de quebra acusados corretamente por `testar-falhas` | 0 | 3 de 3 (100%) | fechamento do marco 1 |

---

## 4. Non-Goals (Fora do Escopo)

- 🟡 NG-01: Interface gráfica ou janela do QEMU. A bancada roda sem janela.
- 🟡 NG-02: Gravar em discos reais. Isso é do componente instalacao-no-vaio.
- 🟡 NG-03: Depurador (gdb) integrado. Pode vir em marco futuro.
- 🟡 NG-04: Enviar teclas ou cliques à máquina virtual. As mãos ficam previstas no canal do monitor, mas o marco 1 não tem teclado no núcleo.
- 🟡 NG-05: Integração contínua no GitHub.

---

## 5. Usuários e Personas

**Usuário primário:** 🟡 o agente desenvolvedor (persona 1), que roda a bancada a cada mudança.
**Usuário secundário:** 🟡 o criador, que pode rodar o mesmo comando para ver o resultado.

**Jornada atual (sem a feature):**
1. 🟡 Não há como ligar o iagOS nem conferir o resultado sem ajuda.

**Jornada futura (com a feature):**
1. 🟡 O agente roda `ligar`.
2. 🟡 A bancada devolve o veredito, o caminho do diário e o da foto.
3. 🟡 O agente lê o trecho relevante do diário e a foto, e corrige ou faz o commit.

---

## 6. Requisitos Funcionais

### 6.1 Requisitos Principais

| ID | Requisito | Prioridade | Critério de Aceite |
|----|-----------|-----------|-------------------|
| RF-01 | 🟡 O sistema deve oferecer a bancada como binário Rust do workspace, chamado por um apelido do cargo (`cargo bancada <subcomando>`). | Must | `cargo bancada --help` lista os subcomandos. |
| RF-02 | 🟡 O subcomando `ligar` deve compilar o carregador (`x86_64-unknown-uefi`) e o núcleo (`x86_64-unknown-none`) e, se a compilação falhar, terminar com o código de saída 3 e a saída do compilador. | Must | Com um erro de sintaxe proposital, o código de saída é 3. |
| RF-03 | 🟡 O subcomando `ligar` deve montar a partição EFI da máquina virtual como pasta, com `EFI/BOOT/BOOTX64.EFI` (o carregador) e `EFI/BOOT/nucleo.elf`, exposta ao QEMU como disco FAT somente de leitura, sem gerar imagem de disco. | Must | O OVMF lança o carregador sem nenhum ajuste manual. |
| RF-04 | 🟡 A bancada deve ligar o QEMU sem janela, com máquina `q35`, 256 MiB de memória, firmware OVMF (`OVMF_CODE_4M.fd` somente leitura e uma cópia nova de `OVMF_VARS_4M.fd` a cada execução), porta serial gravada em arquivo, sem rede e com o monitor em soquete local (QMP). | Must | Duas execuções seguidas não compartilham variáveis do firmware. |
| RF-05 | 🟡 A bancada deve acompanhar o diário enquanto o QEMU roda e decidir assim que a primeira destas condições acontecer: aparece `IAGOS:BOOT:OK` (sucesso), aparece `IAGOS:BOOT:FALHA:` (falha) ou o tempo limite de 20 s se esgota (tempo esgotado). | Must | Teste com os três modos: cada um termina na condição correspondente. |
| RF-06 | 🟡 Em caso de sucesso, a bancada deve esperar 500 ms, tirar a foto da tela pelo monitor em PNG e comparar a foto, pixel a pixel, com a imagem de referência versionada. Diferença de pelo menos um pixel muda o veredito para falha `tela-diferente`. | Must | Alterar a cor de fundo do núcleo faz o veredito virar `tela-diferente`. |
| RF-07 | 🟡 Em falha ou tempo esgotado, a bancada também deve tirar a foto da tela, sem comparar, para o agente examinar. | Must | A foto existe nas três situações. |
| RF-08 | 🟡 Depois da decisão, a bancada deve encerrar o QEMU pelo monitor e, se ele não terminar em 2 s, matar o processo. Nenhum processo QEMU pode sobrar. | Must | Após 10 execuções seguidas, não há QEMU em execução. |
| RF-09 | 🟡 Cada execução deve gravar em `target/bancada/<data-hora>/` os arquivos `diario.txt`, `tela.png` e `veredito.json`, e atualizar o atalho `target/bancada/ultima` para essa pasta. | Must | Os três arquivos existem após cada execução. |
| RF-10 | 🟡 A bancada deve imprimir uma última linha de resumo (`VEREDITO: sucesso`, `VEREDITO: falha <motivo>` ou `VEREDITO: tempo-esgotado`), as 20 últimas linhas do diário em caso de falha, e terminar com código 0 (sucesso), 1 (falha), 2 (tempo esgotado) ou 3 (erro de compilação ou de ambiente). | Must | Códigos conferidos nos testes dos três modos e da compilação quebrada. |
| RF-11 | 🟡 O subcomando `testar-falhas` deve rodar o ciclo três vezes, com os modos de quebra `panico`, `trava` e `sem-nucleo`, e passar só se cada modo produzir o veredito esperado: falha `panico`, tempo esgotado e falha `nucleo-ausente`, respectivamente. | Must | `testar-falhas` termina com 0 no código correto e com 1 se algum modo for aceito como sucesso. |
| RF-12 | 🟡 O subcomando `referencia` deve ligar o iagOS, tirar a foto e gravá-la como nova imagem de referência só depois de mostrar o caminho e pedir confirmação no terminal. | Should | Sem confirmação, a referência não muda. |
| RF-13 | 🟡 A bancada deve conferir o ambiente antes de ligar (QEMU, arquivos do OVMF, alvos do Rust) e falhar com código 3 e a lista do que falta. | Must | Com o OVMF renomeado de propósito, a mensagem nomeia o arquivo ausente. |
| RF-14 | 🟡 A bancada deve registrar no veredito se o KVM foi usado e, quando `/dev/kvm` estiver acessível, ligar o QEMU com aceleração; senão, usar emulação TCG. | Should | O veredito informa `"aceleracao": "tcg"` no Vaio de hoje. |

### 6.2 Fluxo Principal (Happy Path)

1. 🟡 O agente roda `cargo bancada ligar`.
2. 🟡 A bancada confere o ambiente e compila carregador e núcleo.
3. 🟡 A bancada monta a pasta da partição EFI e liga o QEMU sem janela.
4. 🟡 A bancada lê o diário até `IAGOS:BOOT:OK`.
5. 🟡 A bancada tira a foto, compara com a referência e encerra o QEMU.
6. 🟡 A bancada grava diário, foto e veredito e imprime `VEREDITO: sucesso`, com código 0.
7. 🟡 Resultado: o agente sabe, sem ajuda, que o boot deu certo e tem a foto para conferir.

### 6.3 Fluxos Alternativos

**Fluxo Alternativo A, falha no boot:**
1. 🟡 O diário mostra `IAGOS:BOOT:FALHA:<motivo>`.
2. 🟡 A bancada tira a foto, encerra o QEMU, imprime o motivo e as 20 últimas linhas e sai com código 1.

**Fluxo Alternativo B, tempo esgotado:**
1. 🟡 Nenhuma marca aparece em 20 s.
2. 🟡 A bancada tira a foto, encerra o QEMU e sai com código 2.

---

## 7. Requisitos Não-Funcionais

| ID | Requisito | Valor alvo | Observação |
|----|-----------|-----------|------------|
| RNF-01 | 🟡 Desempenho | `ligar` ≤ 30 s com compilação incremental, por TCG | Métrica 1 do PRD. |
| RNF-02 | 🟡 Robustez | 0 processos QEMU órfãos após qualquer saída, inclusive Ctrl+C | A bancada encerra o QEMU ao receber SIGINT ou SIGTERM. |
| RNF-03 | 🟡 Isolamento | Bibliotecas externas da bancada só atrás de módulos de fronteira | Decisão 0009 vale também para ferramentas. |
| RNF-04 | 🟡 Segurança | 0 escritas fora de `target/` e da pasta temporária da execução | A bancada nunca toca em discos reais. |

---

## 8. Design e Interface

**Componentes afetados:** 🟡 linha de comando do agente, QEMU, arquivos em `target/bancada/`.

**Comportamento esperado:**
🟡 A saída é texto simples, pensado para o agente: algumas linhas de progresso, o resumo final numa linha fixa e, em falha, o trecho do diário que importa.

**Estados da UI:**
- 🟡 Estado vazio: sem execuções anteriores, `target/bancada/` é criada.
- 🟡 Estado de carregamento: linhas `compilando`, `ligando` e `aguardando diário (n s)`.
- 🟡 Estado de erro: `VEREDITO: falha <motivo>` ou `VEREDITO: tempo-esgotado`, com o trecho do diário.
- 🟡 Estado de sucesso: `VEREDITO: sucesso` e os caminhos do diário e da foto.

---

## 9. Modelo de Dados

**Entidades novas ou modificadas:**

```
veredito.json {
  resultado: "sucesso" | "falha" | "tempo-esgotado" | "erro-de-ambiente"
  motivo: string | null          // ex.: "panico", "nucleo-ausente", "tela-diferente"
  duracao_ms: inteiro            // da chamada ao veredito
  boot_ms: inteiro | null        // do início do QEMU até a marca
  aceleracao: "kvm" | "tcg"
  modo_de_quebra: "nenhum" | "panico" | "trava" | "sem-nucleo"
  diario: caminho
  tela: caminho
  commit: string                 // hash do HEAD, com sufixo "-sujo" se houver alterações
}

Imagem de referência versionada: bancada/referencia/tela-1280x800.png   // ver OQ-01
```

**Migrações necessárias:** 🟡 Não.

---

## 10. Integrações e Dependências

| Dependência | Tipo | Impacto se indisponível |
|-------------|------|------------------------|
| 🟡 QEMU 10.2.1 (`qemu-system-x86_64`) | Obrigatória | Erro de ambiente, código 3. |
| 🟡 OVMF (`/usr/share/OVMF/OVMF_CODE_4M.fd`, `OVMF_VARS_4M.fd`) | Obrigatória | Erro de ambiente, código 3. |
| 🟡 Rust 1.100.1 com alvos `x86_64-unknown-uefi` e `x86_64-unknown-none` | Obrigatória | Erro de ambiente, código 3. |
| 🟡 KVM | Opcional | Sem KVM, a bancada usa TCG, mais lenta. |
| 🟡 Crates de leitura de PNG e de JSON, se usadas | Opcional, atrás de módulo de fronteira | Podem ser trocadas sem mudar o resto da bancada. |

---

## 11. Edge Cases e Tratamento de Erros

| Cenário | Trigger | Comportamento esperado |
|---------|---------|----------------------|
| 🟡 EC-01: Marca de sucesso e de falha no mesmo diário | Falha depois do sucesso | Vale a primeira marca lida. Como o núcleo só emite o sucesso no fim do caminho feliz, uma falha anterior vence. |
| 🟡 EC-02: Marca partida entre duas leituras do arquivo | Leitura no meio da escrita | A bancada só analisa linhas completas, terminadas em `\n`. |
| 🟡 EC-03: Sequências de controle da ConOut no diário | O OVMF escreve códigos de terminal | As marcas são procuradas como texto dentro da linha, ignorando o que vem antes. |
| 🟡 EC-04: QEMU não sobe | Erro de argumento ou arquivo ausente | Código 3, com a saída de erro do QEMU. |
| 🟡 EC-05: Resolução da foto diferente da referência | OVMF mudou o modo padrão | Falha `tela-diferente`, com as duas resoluções no motivo. |
| 🟡 EC-06: Interrupção pelo usuário | Ctrl+C durante a execução | Encerra o QEMU, grava `veredito.json` com resultado `erro-de-ambiente` e motivo `interrompido`, e sai com código 3. |
| 🟡 EC-07: Duas bancadas ao mesmo tempo | Agente e criador rodando juntos | Cada execução usa sua própria pasta e seu próprio soquete. Nada é compartilhado. |

---

## 12. Segurança e Privacidade

- 🟡 **Autenticação:** não se aplica. É ferramenta local.
- 🟡 **Autorização:** roda como o usuário comum, sem sudo.
- 🟡 **Dados sensíveis:** nenhum.
- 🟡 **Auditoria:** cada execução fica em `target/bancada/<data-hora>/`, fora do git.

---

## 13. Plano de Rollout

- 🟡 **Estratégia:** entra junto com o carregador e o núcleo. A primeira imagem de referência é gerada pelo subcomando `referencia` e conferida pelo criador.
- 🟡 **Como reverter (rollback):** reverter o commit. Não há estado fora de `target/`.
- 🟡 **Monitoramento pós-deploy:** rodar `ligar` 10 vezes seguidas e `testar-falhas` uma vez antes de fechar o marco.

---

## 14. Open Questions

| # | Pergunta | Impacto | Dono | Prazo |
|---|---------|---------|------|-------|
| 🟡 OQ-01 | Qual é a resolução padrão do GOP do OVMF 4M nesta versão? A imagem de referência depende dela. | Médio | agente (reversa-plan, investigação) | antes do to-do |
| 🟡 OQ-02 | A versão 10.2.1 do QEMU grava PNG direto pelo `screendump`, ou é preciso converter de PPM? | Baixo | agente (reversa-plan, investigação) | antes do to-do |

---

## 15. Decisões Tomadas (Decision Log)

| Decisão | Alternativas consideradas | Racional |
|---------|--------------------------|---------|
| 🟡 Foto pelo monitor do QEMU, sem janela | Controle do desktop pelo plugin de *computer use* | Decidido com o criador em 2026-11-30: o monitor dá a imagem exata, roda em segundo plano e não depende da interface do Ubuntu. |
| 🟡 Partição EFI como pasta exposta pelo QEMU | Gerar imagem FAT a cada execução | Menos tempo por ciclo e nenhuma ferramenta extra. |
| 🟡 Comparação exata com imagem de referência | Reconhecimento de texto (OCR) | O boot na máquina virtual é determinístico. A comparação exata é simples e não admite falso positivo. |
| 🟡 Bancada em Rust | Scripts em shell ou Python | Projeto todo em Rust (decisão 0003). |

---

## Apêndice

### Referências
- `_reversa_sdd/prd.md`; `personas.md`; specs `carregador-uefi.md` e `nucleo-minimo.md`.

### Histórico de Revisões
| Versão | Data | Autor | Mudanças |
|--------|------|-------|---------|
| 1.0 | 2026-11-30 | reversa-spec-sdd | Criação inicial |

---

## Relatório de avaliação

🟡 Score: **94.0/100**, em 1 iteração(ões), pelo `spec_scorer.py` em 2026-11-30T21:06:59-03:00.

Observação: os apontamentos restantes do avaliador são falsos positivos. «Sujeito explícito» só reconhece a expressão literal «o sistema», e os requisitos usam sujeitos mais precisos (o carregador, o núcleo, a bancada). Na passagem de boot, os «marcadores não preenchidos» são o tipo `[u8; 8]` do modelo de dados.

```
============================================================
  SPEC QUALITY REPORT
  Arquivo: _reversa_sdd/sdd/bancada.md
============================================================

  SCORE TOTAL: 94.0/100  —  ⭐ Excelente — Pronta para implementação

  BREAKDOWN POR DIMENSÃO:
  Dimensão             Score      Peso     Contribuição
  --------------------------------------------------
  Completude           100%       30%     30.0/pt
  Testabilidade        100%       25%     25.0/pt
  Clareza               70%       20%     14.0/pt
  Escopo               100%       15%     15.0/pt
  Edge Cases           100%       10%     10.0/pt

  ⚠️  MELHORIAS RECOMENDADAS (1):
     ⚠️ Alguns requisitos sem sujeito explícito — quem faz o quê?

  ✅ PONTOS FORTES:
     ✅ Seção 1 (Resumo) presente e preenchida
     ✅ Seção 2 (Contexto) presente e preenchida
     ✅ Seção 3 (Goals) presente e preenchida
     ✅ Seção 4 (Non-Goals) presente e preenchida
     ✅ Seção 5 (Usuários) presente e preenchida

============================================================
```
