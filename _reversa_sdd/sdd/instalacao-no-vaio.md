# Spec: instalacao-no-vaio

**Versão:** 1.0
**Status:** Rascunho
**Autor:** reversa-spec-sdd
**Data:** 2026-11-30
**Reviewers:** iago

> Selo 🟡 PLANEJADO em todos os itens. Fonte: `_reversa_sdd/prd.md`, `personas.md` (jornada da persona 2), decisões 0006 e 0008, regra 4 do `AGENTS.md`.

---

## 1. Resumo

🟡 A instalação no Vaio leva o iagOS do teste na máquina virtual ao hardware real. Ela investiga, só lendo, como o firmware do Vaio pode lançar o carregador, copia `iagos.efi` e `nucleo.elf` para `\EFI\iagOS\` da partição EFI interna depois da confirmação do criador e prova, antes e depois, que o Ubuntu e a NVRAM ficaram intactos.

---

## 2. Contexto e Motivação

**Problema:**
🟡 A máquina virtual esconde diferenças do hardware real. O marco 1 só fecha quando o Vaio escreve «iagOS» na tela de verdade. Gravar na partição EFI interna é gravar em disco real, e um erro pode impedir o Ubuntu de ligar.

**Evidências:**
🟡 Decisão 0008: carregador em `\EFI\iagOS\` da partição EFI interna, com a pasta do Ubuntu intocada. Regra 4 do `AGENTS.md`: mostrar o disco e confirmar antes de gravar. Premissa 1 do PRD: o firmware Sony R0220DD pode não oferecer um `.efi` fora da NVRAM.

**Por que agora:**
🟡 É o último critério de aceite do marco 1.

---

## 3. Goals (Objetivos)

- [ ] 🟡 G-01: Descobrir, sem gravar nada, que caminho o firmware do Vaio oferece para lançar o carregador.
- [ ] 🟡 G-02: Copiar o iagOS para a partição EFI interna só depois da confirmação, gravando apenas dentro de `\EFI\iagOS\`.
- [ ] 🟡 G-03: Provar que a pasta `\EFI\ubuntu\`, a pasta `\EFI\BOOT\` e a NVRAM ficaram iguais.
- [ ] 🟡 G-04: Desfazer a instalação com um comando.

**Métricas de sucesso:**
| Métrica | Baseline atual | Target | Prazo |
|---------|---------------|--------|-------|
| 🟡 Arquivos alterados fora de `\EFI\iagOS\` após a instalação | não medido | = 0 | fechamento do marco 1 |
| 🟡 Entradas de NVRAM alteradas pela instalação | não medido | = 0 | fechamento do marco 1 |
| 🟡 Boots do Vaio que mostram «iagOS» na tela | 0 | ≥ 1 | fechamento do marco 1 |
| 🟡 Boots do Ubuntu bem-sucedidos depois do teste | não medido | ≥ 1 | fechamento do marco 1 |

---

## 4. Non-Goals (Fora do Escopo)

- 🟡 NG-01: Criar ou alterar entradas da NVRAM ou a ordem de boot (`efibootmgr` com escrita).
- 🟡 NG-02: Instalar em qualquer disco que não o interno (Kingston SA400S37480G, PTUUID 2356be1a-4d26-468a-ab46-af771cd19f2e). O SSD portátil fica fora (decisão 0008).
- 🟡 NG-03: Tornar o iagOS a opção padrão de boot.
- 🟡 NG-04: Ligar o Secure Boot ou assinar o carregador.
- 🟡 NG-05: Alterar `/etc/default/grub` ou o GRUB, salvo se a OQ-01 resultar nessa saída e o criador a autorizar, em passo próprio.

---

## 5. Usuários e Personas

**Usuário primário:** 🟡 o criador (persona 2), que autoriza a gravação, escolhe o iagOS no menu e fotografa a tela.
**Usuário secundário:** 🟡 o agente, que prepara os comandos, confere os hashes e lê a foto.

**Jornada atual (sem a feature):**
1. 🟡 O iagOS só existe na máquina virtual.

**Jornada futura (com a feature):**
1. 🟡 O agente investiga o firmware e mostra o disco, a partição e os comandos.
2. 🟡 O criador confirma, e o agente copia para `\EFI\iagOS\` e confere os hashes.
3. 🟡 O criador reinicia, escolhe o iagOS, fotografa a tela e volta ao Ubuntu.

---

## 6. Requisitos Funcionais

### 6.1 Requisitos Principais

| ID | Requisito | Prioridade | Critério de Aceite |
|----|-----------|-----------|-------------------|
| RF-01 | 🟡 O sistema deve oferecer o subcomando `cargo bancada vaio investigar`, só de leitura, que lista as entradas da NVRAM (`efibootmgr -v`, leitura), o conteúdo da partição EFI interna e a versão do firmware, e grava o relatório em `target/bancada/vaio/investigacao.txt`. | Must | O relatório existe, e nenhuma escrita foi feita fora de `target/`. |
| RF-02 | 🟡 O sistema deve identificar a partição EFI interna pelo UUID do sistema de arquivos `4599-11D6` e pelo PTUUID do disco `2356be1a-4d26-468a-ab46-af771cd19f2e`, nunca pelo nome `sdX`, e recusar a instalação se qualquer um dos dois não conferir. | Must | Com o UUID esperado trocado de propósito, a instalação recusa e explica. |
| RF-03 | 🟡 O subcomando `cargo bancada vaio instalar` deve, antes de gravar, mostrar o modelo e o tamanho do disco, a partição, o ponto de montagem, os arquivos de origem com seus hashes SHA-256 e os comandos exatos que vai executar, e só prosseguir se o criador digitar a palavra `INSTALAR`. | Must | Qualquer outra resposta encerra sem gravar. |
| RF-04 | 🟡 Antes da cópia, o sistema deve gravar uma fotografia de referência: o hash SHA-256 de cada arquivo da partição EFI fora de `\EFI\iagOS\` e a saída de `efibootmgr -v`. | Must | O arquivo `target/bancada/vaio/antes.txt` existe antes de qualquer cópia. |
| RF-05 | 🟡 A cópia deve gravar só `\EFI\iagOS\iagos.efi` e `\EFI\iagOS\nucleo.elf`, criando a pasta se não existir, e conferir o hash de cada arquivo depois de gravado. | Must | Os hashes na partição EFI são iguais aos da origem. |
| RF-06 | 🟡 Depois da cópia, o sistema deve refazer a fotografia e compará-la com a de antes, falhando em voz alta, com a lista das diferenças, se qualquer arquivo fora de `\EFI\iagOS\` ou qualquer entrada da NVRAM tiver mudado. | Must | Na instalação normal, o relatório diz «0 diferenças». |
| RF-07 | 🟡 O subcomando `cargo bancada vaio remover` deve apagar só a pasta `\EFI\iagOS\`, com a mesma confirmação (`REMOVER`) e a mesma conferência antes e depois. | Must | Após remover, a partição EFI tem exatamente os arquivos de antes da instalação. |
| RF-08 | 🟡 A instalação deve imprimir o roteiro do teste do criador: reiniciar, abrir o menu de boot pelo caminho descoberto na investigação, escolher o iagOS, fotografar a tela, reiniciar e escolher o Ubuntu. | Must | O roteiro aparece no fim da instalação e em `target/bancada/vaio/roteiro.txt`. |
| RF-09 | 🟡 Os comandos com sudo devem ser executados pelo agente da forma combinada nas notas globais do usuário, sem expor a senha em linha de comando, no histórico ou em arquivo do projeto. Se o modo automático barrar algum, o agente entrega o comando ao criador, um por linha. | Must | Nenhuma senha aparece em `target/`, no git ou na saída. |
| RF-10 | 🟡 O agente deve registrar no `ESTADO.md` o resultado do teste real, com a foto do criador descrita, e fechar o marco 1 só com a foto mostrando «iagOS» e o Ubuntu ligando depois. | Must | O cartão do marco 1 passa a «Entregue» com essas duas evidências. |

### 6.2 Fluxo Principal (Happy Path)

1. 🟡 O agente roda `vaio investigar` e apresenta ao criador o caminho de boot encontrado (ver OQ-01).
2. 🟡 O agente roda `vaio instalar`, que mostra o disco, a partição, os hashes e os comandos.
3. 🟡 O criador digita `INSTALAR`.
4. 🟡 A ferramenta grava a fotografia de antes, copia os dois arquivos, confere os hashes e compara a fotografia de depois: 0 diferenças.
5. 🟡 O criador segue o roteiro, vê «iagOS» na tela, fotografa e volta ao Ubuntu.
6. 🟡 Resultado: o marco 1 fecha com a foto e o Ubuntu intacto.

### 6.3 Fluxos Alternativos

**Fluxo Alternativo A, firmware não oferece o carregador no menu:**
1. 🟡 A investigação conclui que o menu do Vaio só lista entradas da NVRAM.
2. 🟡 O agente apresenta ao criador as saídas da OQ-01, com o risco de cada uma, e não grava nada até a escolha e a autorização.

**Fluxo Alternativo B, carregador falha no Vaio:**
1. 🟡 A tela mostra `IAGOS:BOOT:FALHA:<motivo>` por 10 s, e o firmware volta ao menu.
2. 🟡 O criador fotografa a mensagem, escolhe o Ubuntu, e o agente investiga a partir da foto.

---

## 7. Requisitos Não-Funcionais

| ID | Requisito | Valor alvo | Observação |
|----|-----------|-----------|------------|
| RNF-01 | 🟡 Segurança do disco | 0 escritas fora de `\EFI\iagOS\` | Conferido por hash (RF-06). |
| RNF-02 | 🟡 Reversibilidade | Remoção completa com 1 comando | RF-07. |
| RNF-03 | 🟡 Rastreabilidade | 100% das gravações precedidas de fotografia e confirmação | Regra 4 do `AGENTS.md`. |

---

## 8. Design e Interface

**Componentes afetados:** 🟡 partição EFI interna (montada em `/boot/efi`), NVRAM (só leitura), terminal do criador.

**Comportamento esperado:**
🟡 Toda gravação é precedida de um quadro de confirmação com disco, partição, arquivos e comandos. A palavra de confirmação é longa e explícita, para não ser digitada por engano.

**Estados da UI:**
- 🟡 Estado vazio: `\EFI\iagOS\` não existe. `vaio remover` informa que não há o que remover.
- 🟡 Estado de carregamento: linhas `fotografando`, `copiando` e `conferindo`.
- 🟡 Estado de erro: diferenças listadas, com a orientação de não reiniciar até o agente analisar.
- 🟡 Estado de sucesso: «0 diferenças» e o roteiro do teste.

---

## 9. Modelo de Dados

**Entidades novas ou modificadas:**

```
Partição EFI interna (vfat, UUID 4599-11D6) {
  \EFI\ubuntu\...        // intocada
  \EFI\BOOT\...          // intocada
  \EFI\iagOS\iagos.efi   // nova
  \EFI\iagOS\nucleo.elf  // nova
}

target/bancada/vaio/ {
  investigacao.txt
  antes.txt              // hashes + efibootmgr -v
  depois.txt
  roteiro.txt
}
```

**Migrações necessárias:** 🟡 Não.

---

## 10. Integrações e Dependências

| Dependência | Tipo | Impacto se indisponível |
|-------------|------|------------------------|
| 🟡 Partição EFI interna montada em `/boot/efi` | Obrigatória | Sem montagem, a instalação recusa e explica. |
| 🟡 `efibootmgr` (só leitura) | Obrigatória | Sem ele, a investigação e a conferência da NVRAM falham, e a instalação não prossegue. |
| 🟡 sudo, pela forma combinada com o usuário | Obrigatória | Sem ele, o agente entrega os comandos ao criador. |
| 🟡 Firmware Sony R0220DD | Obrigatória | É o alvo do teste real. |

---

## 11. Edge Cases e Tratamento de Erros

| Cenário | Trigger | Comportamento esperado |
|---------|---------|----------------------|
| 🟡 EC-01: Partição EFI não montada | `/boot/efi` vazio | Recusa e mostra o comando de montagem para o criador avaliar. |
| 🟡 EC-02: UUID ou PTUUID diferente | Disco trocado ou outro computador | Recusa, sem gravar. |
| 🟡 EC-03: Pouco espaço livre na partição EFI | Menos de 2 MiB livres | Recusa antes de gravar. |
| 🟡 EC-04: `\EFI\iagOS\` já existe | Instalação anterior | Mostra os hashes antigos e novos e pede a mesma confirmação para substituir. |
| 🟡 EC-05: Diferença detectada fora de `\EFI\iagOS\` | Algo mudou durante a cópia | Falha em voz alta com a lista, sem tentar corrigir sozinho, e orienta a não reiniciar. |
| 🟡 EC-06: Queda de energia durante a cópia | A bateria do Vaio está inutilizada, e ele desliga na hora | Os arquivos do Ubuntu não estão sendo gravados. Na volta, `vaio remover` ou nova instalação refaz `\EFI\iagOS\`, e a conferência por hash detecta arquivos parciais. |
| 🟡 EC-07: Modo automático barra um comando com sudo | Política do Claude Code | O agente entrega o comando ao criador, um por linha, sem contornar. |

---

## 12. Segurança e Privacidade

- 🟡 **Autenticação:** gravações exigem sudo e a confirmação explícita do criador.
- 🟡 **Autorização:** só o criador autoriza. Pedido na conversa vale para aquela gravação, não para as seguintes.
- 🟡 **Dados sensíveis:** a senha do sudo nunca aparece em comandos, arquivos do projeto ou saída.
- 🟡 **Auditoria:** fotografias de antes e depois e o relatório em `target/bancada/vaio/`.

---

## 13. Plano de Rollout

- 🟡 **Estratégia:** só depois de a bancada passar em `ligar` 10 vezes e em `testar-falhas`. Primeiro a investigação, depois a decisão do caminho com o criador, depois a cópia.
- 🟡 **Como reverter (rollback):** `cargo bancada vaio remover`. Se o Ubuntu não ligar, segurar Esc no boot para o GRUB e escolher o Ubuntu. A pasta `\EFI\ubuntu\` não foi tocada.
- 🟡 **Monitoramento pós-deploy:** o primeiro boot do Ubuntu depois do teste confirma o critério de aceite.

---

## 14. Open Questions

| # | Pergunta | Impacto | Dono | Prazo |
|---|---------|---------|------|-------|
| 🟡 OQ-01 | Como o criador vai lançar `\EFI\iagOS\iagos.efi`? Saídas possíveis, em ordem de menor risco: (a) o menu do firmware permite escolher um arquivo `.efi`; (b) o GRUB oferece o carregador numa entrada nova que encadeia o `iagos.efi`, alterando a configuração do GRUB; (c) um registro novo na NVRAM. As saídas (b) e (c) exigem autorização expressa do criador. | Alto | iago, com a investigação do agente | antes da instalação |
| 🟡 OQ-02 | Como se abre o menu de boot do firmware Sony R0220DD: botão ASSIST com o Vaio desligado, F11 ou F12 na partida? | Médio | iago | antes da instalação |

---

## 15. Decisões Tomadas (Decision Log)

| Decisão | Alternativas consideradas | Racional |
|---------|--------------------------|---------|
| 🟡 Partição EFI interna, pasta `\EFI\iagOS\` | ESP do SSD portátil; pendrive | Decisão 0008. O SSD portátil está fora do projeto. |
| 🟡 Fotografia por hash antes e depois | Confiar na cópia | Prova objetiva de que o Ubuntu não foi afetado. |
| 🟡 Palavra de confirmação explícita | Sim/não | Reduz o risco de confirmar por engano. |

---

## Apêndice

### Referências
- `_reversa_sdd/prd.md`; `personas.md`; spec `carregador-uefi.md`.
- `docs/decisoes/0006-vaio-como-bancada.md`, `docs/decisoes/0008-bancada-no-ubuntu-interno.md`.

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
  Arquivo: _reversa_sdd/sdd/instalacao-no-vaio.md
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
