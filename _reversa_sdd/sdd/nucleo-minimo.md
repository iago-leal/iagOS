# Spec: nucleo-minimo

**Versão:** 1.0
**Status:** Rascunho
**Autor:** reversa-spec-sdd
**Data:** 2026-11-30
**Reviewers:** iago

> Selo 🟡 PLANEJADO em todos os itens. Fonte: `_reversa_sdd/prd.md`, decisões 0003, 0004, 0005 e 0009.

---

## 1. Resumo

🟡 O núcleo mínimo é o primeiro núcleo do iagOS. Ele recebe a passagem de boot, escreve «iagOS» na tela com uma fonte própria e no diário serial, e termina emitindo uma marca de sucesso que a bancada lê. Em pânico, emite a marca de falha com o motivo e para.

---

## 2. Contexto e Motivação

**Problema:**
🟡 O marco 1 precisa de prova verificável de que o iagOS assumiu a máquina: uma prova legível pelo agente (diário) e outra visível ao criador (tela). Sem núcleo, o carregador não tem a quem entregar o controle.

**Evidências:**
🟡 PRD, seções 4 e 9. Decisão 0005, item 4: cada boot de teste termina com uma marca no diário.

**Por que agora:**
🟡 O núcleo é a base de todas as frentes seguintes (memória, tarefas, dispositivos).

---

## 3. Goals (Objetivos)

- [ ] 🟡 G-01: Escrever «iagOS» na tela, centralizado, com a fonte própria do iagOS.
- [ ] 🟡 G-02: Escrever no diário as linhas de progresso e a marca de sucesso `IAGOS:BOOT:OK`.
- [ ] 🟡 G-03: Em qualquer pânico, emitir `IAGOS:BOOT:FALHA:<motivo>` no diário e na tela, e parar sem reiniciar.

**Métricas de sucesso:**
| Métrica | Baseline atual | Target | Prazo |
|---------|---------------|--------|-------|
| 🟡 Boots na máquina virtual terminados com `IAGOS:BOOT:OK` | 0 | 10 de 10 (100%) | fechamento do marco 1 |
| 🟡 Tempo do salto do carregador até `IAGOS:BOOT:OK`, por emulação | não medido | ≤ 2 s | fechamento do marco 1 |
| 🟡 Pânicos provocados que produzem marca de falha | não medido | 100% | fechamento do marco 1 |

---

## 4. Non-Goals (Fora do Escopo)

- 🟡 NG-01: Paginação própria, alocador de memória e uso do heap.
- 🟡 NG-02: Tabela de interrupções (IDT), exceções tratadas, temporizador e multitarefa.
- 🟡 NG-03: Teclado, mouse, discos ou qualquer driver próprio, inclusive o de vídeo.
- 🟡 NG-04: Caracteres fora do ASCII imprimível (acentos, Unicode) na fonte.
- 🟡 NG-05: Desligar ou reiniciar a máquina por conta própria. No fim, o núcleo para em espera (`hlt` em laço).

---

## 5. Usuários e Personas

**Usuário primário:** 🟡 o agente desenvolvedor, que lê o diário e a foto da tela pela bancada.
**Usuário secundário:** 🟡 o criador, que vê o nome na tela do Vaio real.

**Jornada atual (sem a feature):**
1. 🟡 Não há núcleo nem prova de que o iagOS rodou.

**Jornada futura (com a feature):**
1. 🟡 O núcleo recebe o controle e valida a passagem.
2. 🟡 O núcleo escreve o nome na tela e no diário.
3. 🟡 O núcleo emite `IAGOS:BOOT:OK` e fica em espera.

---

## 6. Requisitos Funcionais

### 6.1 Requisitos Principais

| ID | Requisito | Prioridade | Critério de Aceite |
|----|-----------|-----------|-------------------|
| RF-01 | 🟡 O sistema deve produzir o núcleo como ELF64 estático para `x86_64-unknown-none`, sem `std`, com ponto de entrada `sysv64` que recebe o endereço da passagem de boot. | Must | O carregador aceita o arquivo e o núcleo recebe a passagem. |
| RF-02 | 🟡 O núcleo deve inicializar a porta serial COM1 (0x3F8, 115200 bauds, 8N1) e escrever `IAGOS:NUCLEO:INICIO` como primeira linha. | Must | A linha aparece no diário da máquina virtual. |
| RF-03 | 🟡 O núcleo deve validar a passagem de boot (spec passagem-de-boot, RF-06) e escrever no diário uma linha `IAGOS:NUCLEO:VIDEO <largura>x<altura> <formato>` e outra `IAGOS:NUCLEO:MEMORIA <regiões> regioes <KiB livres> KiB livres`. | Must | As duas linhas aparecem no diário com valores maiores que zero. |
| RF-04 | 🟡 O núcleo deve pintar a tela inteira com a cor de fundo do iagOS (RGB 0x10, 0x15, 0x21) e escrever «iagOS» em cor clara (RGB 0xE7, 0xED, 0xF5), centralizado, com cada pixel da fonte ampliado 4 vezes. | Must | Na foto da máquina virtual, o texto está centralizado com tolerância de 1 pixel, e a foto é igual à imagem de referência (spec bancada). |
| RF-05 | 🟡 O núcleo deve conter uma fonte de mapa de bits própria do iagOS, de 8×16 pixels por caractere, cobrindo o ASCII imprimível (0x20 a 0x7E), desenhada no próprio projeto. | Must | Teste unitário: todos os 95 caracteres têm glifo. O espaço é vazio e os demais têm ao menos um pixel aceso. |
| RF-06 | 🟡 O núcleo deve escrever na tela tanto em `Rgb8` quanto em `Bgr8`, respeitando o passo de linha informado, sem supor que o passo é igual à largura. | Must | Teste unitário da função de pixel nos dois formatos, com passo maior que a largura. |
| RF-07 | 🟡 Depois de desenhar o nome, o núcleo deve escrever `IAGOS:BOOT:OK` no diário, como última linha do caminho feliz, e entrar em espera (`hlt` em laço). | Must | `IAGOS:BOOT:OK` é a última linha do diário da máquina virtual. |
| RF-08 | 🟡 O tratador de pânico do núcleo deve escrever `IAGOS:BOOT:FALHA:panico` no diário, seguido da mensagem e do local do pânico, mostrar a mesma mensagem na tela, se o vídeo já estiver disponível, e parar em espera. | Must | Com o modo de quebra `panico` (spec bancada), o diário contém a marca e nenhuma `IAGOS:BOOT:OK`. |
| RF-09 | 🟡 O núcleo deve aceitar modos de quebra proposital, escolhidos na compilação, que provocam pânico antes do nome (`panico`) ou laço infinito sem marca (`trava`). Os modos ficam fora da compilação normal. | Must | A compilação normal não contém o código dos modos de quebra. A bancada consegue pedir cada um. |
| RF-10 | 🟡 A marca `IAGOS:BOOT:OK` só pode ser emitida por um único ponto do código, no fim do caminho feliz. | Must | Inspeção: uma única ocorrência da cadeia no código-fonte do núcleo. |

### 6.2 Fluxo Principal (Happy Path)

1. 🟡 O núcleo recebe o controle do carregador com o endereço da passagem.
2. 🟡 O núcleo inicializa a COM1 e escreve `IAGOS:NUCLEO:INICIO`.
3. 🟡 O núcleo valida a passagem e registra vídeo e memória no diário.
4. 🟡 O núcleo pinta o fundo e escreve «iagOS» centralizado.
5. 🟡 O núcleo escreve `IAGOS:BOOT:OK` e entra em espera.
6. 🟡 Resultado: a tela mostra o nome, e o diário termina com a marca de sucesso.

### 6.3 Fluxos Alternativos

**Fluxo Alternativo A, pânico:**
1. 🟡 Qualquer passo falha ou o modo `panico` está ativo.
2. 🟡 O tratador escreve `IAGOS:BOOT:FALHA:panico` com mensagem e local, mostra na tela e para.

**Fluxo Alternativo B, hardware real sem porta serial:**
1. 🟡 No Vaio não existe a COM1. As escritas na porta não têm efeito.
2. 🟡 O núcleo segue igual. A tela é a única prova, e o diário fica vazio.

---

## 7. Requisitos Não-Funcionais

| ID | Requisito | Valor alvo | Observação |
|----|-----------|-----------|------------|
| RNF-01 | 🟡 Desempenho | ≤ 2 s do salto até `IAGOS:BOOT:OK`, por emulação TCG | Parte do orçamento de 30 s do ciclo. |
| RNF-02 | 🟡 Tamanho | ELF ≤ 256 KiB em modo release | |
| RNF-03 | 🟡 Determinismo | A mesma compilação gera a mesma imagem de tela, pixel por pixel, na mesma resolução | Condição para a comparação com a imagem de referência. |
| RNF-04 | 🟡 Isolamento | 0 crates externas, além de `core` | O núcleo do marco 1 não precisa de bibliotecas. |

---

## 8. Design e Interface

**Componentes afetados:** 🟡 quadro de vídeo, porta serial COM1.

**Comportamento esperado:**
🟡 A tela inteira fica na cor de fundo, com «iagOS» no centro. Nenhum outro texto aparece no caminho feliz.

**Estados da UI:**
- 🟡 Estado vazio: fundo na cor do iagOS, deixado pelo carregador.
- 🟡 Estado de carregamento: não visível; dura menos que um quadro.
- 🟡 Estado de erro: mensagem de pânico, em cor de erro (RGB 0xEF, 0x8A, 0x7E), no canto superior esquerdo, sobre o fundo.
- 🟡 Estado de sucesso: «iagOS» centralizado.

---

## 9. Modelo de Dados

**Entidades novas ou modificadas:**

```
Linhas do diário (texto ASCII, uma por linha, terminadas em \n) {
  IAGOS:NUCLEO:INICIO
  IAGOS:NUCLEO:VIDEO <largura>x<altura> <Rgb8|Bgr8>
  IAGOS:NUCLEO:MEMORIA <n> regioes <kib> KiB livres
  IAGOS:BOOT:OK                         // só no caminho feliz
  IAGOS:BOOT:FALHA:<motivo> <detalhe>   // só em falha
}
```

**Migrações necessárias:** 🟡 Não.

---

## 10. Integrações e Dependências

| Dependência | Tipo | Impacto se indisponível |
|-------------|------|------------------------|
| 🟡 Passagem de boot entregue pelo carregador | Obrigatória | Sem ela o núcleo emite falha `passagem-invalida`. |
| 🟡 Porta serial COM1 | Opcional | Ausente no Vaio real: o diário fica vazio e a tela é a prova. |
| 🟡 Quadro de vídeo do firmware (GOP) | Obrigatória | Sem ele o carregador já falha antes do salto. |

---

## 11. Edge Cases e Tratamento de Erros

| Cenário | Trigger | Comportamento esperado |
|---------|---------|----------------------|
| 🟡 EC-01: Passagem inválida | Assinatura, versão ou tamanho errados | Falha `passagem-invalida` no diário e parada. Sem vídeo confiável, nada é desenhado. |
| 🟡 EC-02: Tela menor que o texto | Largura menor que 5 × 8 × 4 = 160 pixels ou altura menor que 64 | Desenha com fator 1 em vez de 4. Se ainda não couber, registra no diário `IAGOS:NUCLEO:AVISO tela-pequena` e emite a marca de sucesso. |
| 🟡 EC-03: Passo de linha maior que a largura | Firmware com preenchimento por linha | O desenho usa o passo, sem distorção. |
| 🟡 EC-04: Pânico dentro do tratador de pânico | Falha ao escrever a mensagem | O segundo pânico só escreve `IAGOS:BOOT:FALHA:panico-duplo` na serial e para. |
| 🟡 EC-05: Porta serial ausente | Hardware real | As escritas são ignoradas pelo hardware. O núcleo não espera confirmação da porta além de um limite de 1000 tentativas por byte. |
| 🟡 EC-06: Modo `trava` ativo | Teste de falso positivo | O núcleo entra em laço sem emitir nenhuma marca. Quem acusa a falha é o tempo limite da bancada. |

---

## 12. Segurança e Privacidade

- 🟡 **Autenticação:** não se aplica no marco 1.
- 🟡 **Autorização:** não se aplica.
- 🟡 **Dados sensíveis:** nenhum. O núcleo não lê nem grava discos.
- 🟡 **Auditoria:** o diário registra cada boot.

---

## 13. Plano de Rollout

- 🟡 **Estratégia:** máquina virtual primeiro, pela bancada. Depois, o Vaio real.
- 🟡 **Como reverter (rollback):** reverter o commit. No Vaio, remover a pasta `\EFI\iagOS\`.
- 🟡 **Monitoramento pós-deploy:** a bancada compara diário e tela a cada boot.

---

## 14. Open Questions

| # | Pergunta | Impacto | Dono | Prazo |
|---|---------|---------|------|-------|
| 🟡 OQ-01 | O desenho dos 95 glifos da fonte é feito pelo agente e revisado pelo criador, ou o criador quer desenhar algum? | Baixo | iago | antes do coding |

---

## 15. Decisões Tomadas (Decision Log)

| Decisão | Alternativas consideradas | Racional |
|---------|--------------------------|---------|
| 🟡 Fonte própria de 8×16 | Fontes de terceiros (Terminus, fontes do VGA) | Projeto original (decisão 0004), sem dependência de licença de fonte. |
| 🟡 Marca de sucesso única no fim do caminho feliz | Várias marcas de progresso valendo como sucesso | Evita falso positivo (métrica 3 do PRD). |
| 🟡 Parar em espera, sem desligar | Desligar pela ACPI | Desligar exige ACPI, fora do escopo. A bancada encerra o QEMU depois da foto. |

---

## Apêndice

### Referências
- `_reversa_sdd/prd.md`; specs `passagem-de-boot.md` e `bancada.md`.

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
  Arquivo: _reversa_sdd/sdd/nucleo-minimo.md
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
