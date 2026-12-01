# Spec: passagem-de-boot

**Versão:** 1.0
**Status:** Rascunho
**Autor:** reversa-spec-sdd
**Data:** 2026-11-30
**Reviewers:** iago

> Selo 🟡 PLANEJADO em todos os itens. Fonte: `_reversa_sdd/prd.md`, decisões 0005 e 0009.

---

## 1. Resumo

🟡 A passagem de boot é o contrato, com tipos próprios do iagOS, que o carregador entrega ao núcleo no momento em que transfere o controle. Ela descreve o quadro de vídeo, o mapa de memória e a pilha do núcleo. É o que impede o núcleo de depender de qualquer biblioteca do UEFI (decisão 0009).

---

## 2. Contexto e Motivação

**Problema:**
🟡 O carregador conversa com o firmware UEFI, e o núcleo não pode conversar com ele: depois da saída dos serviços de boot, o firmware some. O núcleo precisa receber, numa forma estável e própria, tudo o que o firmware sabia e que ele vai usar. Sem um contrato explícito, os tipos da crate `uefi` vazariam para o núcleo e o acoplariam a ela.

**Evidências:**
🟡 Decisão 0009: bibliotecas de terceiros só atrás de interface própria. Decisão 0005: carregador próprio, núcleo construído de dentro para fora.

**Por que agora:**
🟡 É a primeira fronteira do sistema. Tudo o que o núcleo fizer nos marcos seguintes (memória, tarefas, dispositivos) parte do que essa estrutura entrega.

---

## 3. Goals (Objetivos)

- [ ] 🟡 G-01: O núcleo recebe o quadro de vídeo e o mapa de memória sem conhecer nenhum tipo de biblioteca externa.
- [ ] 🟡 G-02: Carregador e núcleo de versões incompatíveis se detectam e falham com mensagem clara, em vez de corromper memória.
- [ ] 🟡 G-03: O contrato tem layout de memória fixo e documentado, independente do compilador.

**Métricas de sucesso:**
| Métrica | Baseline atual | Target | Prazo |
|---------|---------------|--------|-------|
| 🟡 Tipos de crate externa visíveis no código do núcleo | não existe código | = 0 | fechamento do marco 1 |
| 🟡 Boots na máquina virtual em que o núcleo valida a passagem com sucesso | 0 | 10 de 10 (100%) | fechamento do marco 1 |

---

## 4. Non-Goals (Fora do Escopo)

- 🟡 NG-01: Tabelas ACPI, SMBIOS ou ponteiros para tabelas do firmware. Ficam para marcos que precisarem de dispositivos.
- 🟡 NG-02: Linha de comando ou parâmetros de boot para o núcleo.
- 🟡 NG-03: Módulos adicionais carregados junto com o núcleo (sistema de arquivos inicial).
- 🟡 NG-04: Compatibilidade com protocolos de boot de terceiros (Multiboot, Limine, Linux boot protocol).

---

## 5. Usuários e Personas

**Usuário primário:** 🟡 o agente desenvolvedor, que escreve o carregador e o núcleo e precisa de uma fronteira estável entre os dois.
**Usuário secundário:** 🟡 o criador, indiretamente: o contrato garante que o núcleo não fica preso a uma biblioteca.

**Jornada atual (sem a feature):**
1. 🟡 Não existe núcleo. Qualquer informação do firmware só existe dentro do carregador.

**Jornada futura (com a feature):**
1. 🟡 O carregador preenche a passagem com o que obteve do firmware.
2. 🟡 O núcleo recebe um ponteiro para ela, confere a assinatura e a versão e passa a usar só os tipos do iagOS.

---

## 6. Requisitos Funcionais

### 6.1 Requisitos Principais

| ID | Requisito | Prioridade | Critério de Aceite |
|----|-----------|-----------|-------------------|
| RF-01 | 🟡 O sistema deve definir a passagem de boot num módulo próprio do iagOS, compartilhado por carregador e núcleo, com representação `#[repr(C)]` e sem nenhum tipo de crate externa. | Must | Inspeção: o módulo não importa nenhuma crate além de `core`. |
| RF-02 | 🟡 A passagem deve começar por uma assinatura fixa de 8 bytes, `b"IAGOSBOO"`, seguida de um número de versão do contrato (inteiro de 32 bits, valor 1 neste marco) e do tamanho total da estrutura em bytes. | Must | Teste unitário: estrutura criada pelo construtor tem assinatura, versão 1 e tamanho iguais a `size_of`. |
| RF-03 | 🟡 A passagem deve descrever o quadro de vídeo: endereço físico do início, largura e altura em pixels, passo de linha em pixels e formato de pixel (`Rgb8` ou `Bgr8`, 32 bits por pixel). | Must | Teste unitário de layout e, na máquina virtual, o núcleo registra no diário os valores recebidos. |
| RF-04 | 🟡 A passagem deve descrever o mapa de memória como uma lista contígua de regiões, cada uma com endereço físico inicial, tamanho em bytes e tipo do iagOS (`Livre`, `Reservada`, `Carregador`, `Nucleo`, `PilhaNucleo`, `Firmware`, `Acpi`, `Defeituosa`), acompanhada do número de regiões. | Must | Na máquina virtual, o núcleo registra no diário o total de regiões e de memória livre em KiB, ambos maiores que zero. |
| RF-05 | 🟡 A passagem deve informar o endereço e o tamanho da pilha reservada ao núcleo. | Must | O núcleo confere que o seu ponteiro de pilha inicial está dentro da faixa informada. |
| RF-06 | 🟡 O núcleo deve validar assinatura, versão e tamanho antes de usar qualquer outro campo. Se algum não conferir, o núcleo deve emitir a marca de falha com o motivo `passagem-invalida` e parar. | Must | Teste unitário da função de validação com assinatura, versão e tamanho errados: cada caso devolve o erro correspondente. |
| RF-07 | 🟡 A tradução dos tipos de memória do UEFI para os tipos do iagOS deve ficar no carregador, numa tabela única e explícita. | Must | Inspeção e teste unitário da tabela de tradução, cobrindo todos os tipos de memória definidos pelo UEFI 2.x. |
| RF-08 | 🟡 A passagem e o mapa de memória devem ficar numa região marcada como `Carregador` no próprio mapa, para que o núcleo nunca a trate como livre. | Should | Teste na máquina virtual: o endereço da passagem cai numa região `Carregador`. |

### 6.2 Fluxo Principal (Happy Path)

1. 🟡 O carregador obtém do firmware o quadro de vídeo e reserva a pilha do núcleo.
2. 🟡 O carregador reserva memória para a passagem e para o mapa de memória, com folga para as regiões que surgirem na saída dos serviços de boot.
3. 🟡 O carregador sai dos serviços de boot, traduz o mapa final de memória para os tipos do iagOS e preenche a passagem.
4. 🟡 O carregador salta para o ponto de entrada do núcleo, passando o endereço da passagem no primeiro argumento (convenção `sysv64`).
5. 🟡 O núcleo valida assinatura, versão e tamanho e passa a usar os campos.
6. 🟡 Resultado: o núcleo conhece a tela, a memória e a pilha sem nenhum tipo de biblioteca externa.

### 6.3 Fluxos Alternativos

**Fluxo Alternativo A, versão incompatível:**
1. 🟡 Carregador de uma versão e núcleo de outra são combinados.
2. 🟡 O núcleo detecta versão diferente de 1, emite `IAGOS:BOOT:FALHA:passagem-invalida` e para.

---

## 7. Requisitos Não-Funcionais

| ID | Requisito | Valor alvo | Observação |
|----|-----------|-----------|------------|
| RNF-01 | 🟡 Estabilidade de layout | Layout `#[repr(C)]` com campos de largura fixa (`u32`, `u64`) | Nenhum `usize`, `bool` ou `enum` sem representação explícita na estrutura. |
| RNF-02 | 🟡 Tamanho | Estrutura principal ≤ 4096 bytes, sem contar o mapa de memória | Cabe numa página. |
| RNF-03 | 🟡 Isolamento | 0 dependências fora de `core` | Decisão 0009. |

---

## 8. Design e Interface

**Componentes afetados:** 🟡 carregador-uefi (produtor) e nucleo-minimo (consumidor).

**Comportamento esperado:**
🟡 É uma interface entre programas, não uma tela. A versão do contrato sobe sempre que um campo muda de posição, de tipo ou de significado.

**Estados da UI:**
- 🟡 Estado vazio: não se aplica.
- 🟡 Estado de carregamento: não se aplica.
- 🟡 Estado de erro: passagem inválida produz a marca `IAGOS:BOOT:FALHA:passagem-invalida`.
- 🟡 Estado de sucesso: o núcleo registra no diário a resolução da tela e a memória livre.

---

## 9. Modelo de Dados

**Entidades novas ou modificadas:**

```
PassagemDeBoot {
  assinatura: [u8; 8]          // b"IAGOSBOO"
  versao: u32                  // 1 neste marco
  tamanho: u32                 // size_of::<PassagemDeBoot>()
  video: QuadroDeVideo
  memoria_regioes: u64         // endereço físico do primeiro RegiaoDeMemoria
  memoria_quantidade: u64      // número de regiões
  pilha_inicio: u64            // endereço físico mais baixo da pilha
  pilha_tamanho: u64           // em bytes
}

QuadroDeVideo {
  endereco: u64                // endereço físico do primeiro pixel
  largura: u32                 // pixels
  altura: u32                  // pixels
  passo: u32                   // pixels por linha (>= largura)
  formato: u32                 // 1 = Rgb8, 2 = Bgr8
}

RegiaoDeMemoria {
  inicio: u64                  // endereço físico
  tamanho: u64                 // bytes
  tipo: u32                    // tipo do iagOS (RF-04)
  reservado: u32               // zero
}
```

**Migrações necessárias:** 🟡 Não. Não há dado persistido.

---

## 10. Integrações e Dependências

| Dependência | Tipo | Impacto se indisponível |
|-------------|------|------------------------|
| 🟡 `core` do Rust | Obrigatória | Sem ela não há compilação. Nenhuma outra dependência é admitida. |

---

## 11. Edge Cases e Tratamento de Erros

| Cenário | Trigger | Comportamento esperado |
|---------|---------|----------------------|
| 🟡 EC-01: Assinatura errada | Ponteiro inválido ou memória sobrescrita | O núcleo emite `IAGOS:BOOT:FALHA:passagem-invalida` e para. |
| 🟡 EC-02: Versão diferente | Carregador e núcleo de versões diferentes | Mesma marca de falha, com a versão recebida registrada no diário. |
| 🟡 EC-03: Mapa de memória maior que o espaço reservado | O firmware cria regiões novas durante a saída dos serviços de boot | O carregador reserva folga de pelo menos 8 regiões e, se ainda faltar, falha antes do salto com `mapa-de-memoria-cheio`. |
| 🟡 EC-04: Formato de pixel fora de `Rgb8` e `Bgr8` | Firmware entrega `Bitmask` ou `BltOnly` | O carregador falha antes do salto com `formato-de-video-nao-suportado` (ver carregador-uefi). |
| 🟡 EC-05: Zero regiões livres | Mapa de memória anômalo | O núcleo registra o aviso no diário e continua: o marco 1 não aloca memória. |

---

## 12. Segurança e Privacidade

- 🟡 **Autenticação:** não se aplica. É estrutura em memória, sem usuário.
- 🟡 **Autorização:** não se aplica.
- 🟡 **Dados sensíveis:** nenhum.
- 🟡 **Auditoria:** os valores recebidos vão para o diário a cada boot.

---

## 13. Plano de Rollout

- 🟡 **Estratégia:** entra junto com o carregador e o núcleo, na mesma versão.
- 🟡 **Como reverter (rollback):** reverter o commit. Não há dado persistido.
- 🟡 **Monitoramento pós-deploy:** a bancada confere no diário a linha com resolução e memória livre a cada boot.

---

## 14. Open Questions

| # | Pergunta | Impacto | Dono | Prazo |
|---|---------|---------|------|-------|
| 🟡 OQ-01 | O módulo compartilhado vira uma crate própria do workspace ou um arquivo incluído nos dois binários? | Baixo | agente (reversa-plan) | antes do to-do |

---

## 15. Decisões Tomadas (Decision Log)

| Decisão | Alternativas consideradas | Racional |
|---------|--------------------------|---------|
| 🟡 Contrato próprio com assinatura e versão | Repassar a tabela do sistema UEFI ao núcleo | A tabela do UEFI acoplaria o núcleo ao firmware e à crate (decisão 0009). |
| 🟡 Convenção `sysv64` no salto | Convenção `efiapi` (Microsoft x64) | O núcleo é compilado para `x86_64-unknown-none`, cuja convenção nativa é `sysv64`. Declarar a convenção explicitamente nos dois lados evita ambiguidade. |

---

## Apêndice

### Referências
- `_reversa_sdd/prd.md`, seções 4 e 6.
- `docs/decisoes/0005-base-de-boot-e-olhos-do-agente.md`, `docs/decisoes/0009-bibliotecas-de-terceiros-sem-acoplamento.md`.

### Histórico de Revisões
| Versão | Data | Autor | Mudanças |
|--------|------|-------|---------|
| 1.0 | 2026-11-30 | reversa-spec-sdd | Criação inicial |

---

## Relatório de avaliação

🟡 Score: **83.0/100**, em 1 iteração(ões), pelo `spec_scorer.py` em 2026-11-30T21:06:59-03:00.

Observação: os apontamentos restantes do avaliador são falsos positivos. «Sujeito explícito» só reconhece a expressão literal «o sistema», e os requisitos usam sujeitos mais precisos (o carregador, o núcleo, a bancada). Na passagem de boot, os «marcadores não preenchidos» são o tipo `[u8; 8]` do modelo de dados.

```
============================================================
  SPEC QUALITY REPORT
  Arquivo: _reversa_sdd/sdd/passagem-de-boot.md
============================================================

  SCORE TOTAL: 83.0/100  —  ✅ Boa — Pronta com ajustes menores

  BREAKDOWN POR DIMENSÃO:
  Dimensão             Score      Peso     Contribuição
  --------------------------------------------------
  Completude            63%       30%     19.0/pt
  Testabilidade        100%       25%     25.0/pt
  Clareza               70%       20%     14.0/pt
  Escopo               100%       15%     15.0/pt
  Edge Cases           100%       10%     10.0/pt

  ❌ GAPS CRÍTICOS (1):
     ❌ 3 placeholder(s) não preenchido(s) — spec incompleta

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
