# Spec: carregador-uefi

**Versão:** 1.0
**Status:** Rascunho
**Autor:** reversa-spec-sdd
**Data:** 2026-11-30
**Reviewers:** iago

> Selo 🟡 PLANEJADO em todos os itens. Fonte: `_reversa_sdd/prd.md`, decisões 0005, 0008 e 0009.

---

## 1. Resumo

🟡 O carregador é o primeiro código do iagOS que o computador executa. Ele é um aplicativo UEFI em Rust que lê o núcleo da mesma pasta da partição EFI de onde foi lançado, obtém do firmware o quadro de vídeo e o mapa de memória, sai dos serviços de boot e entrega o controle ao núcleo pela passagem de boot.

---

## 2. Contexto e Motivação

**Problema:**
🟡 Sem carregador, nada do iagOS roda. A decisão 0005 exige carregador próprio, sobre UEFI, e proíbe carregadores prontos (GRUB, Limine, crate `bootloader`) como caminho de boot do iagOS.

**Evidências:**
🟡 Decisão 0005, item 2. PRD, seção 4: escopo do marco 1.

**Por que agora:**
🟡 É o ponto de partida do marco 1 e de todo o sistema.

---

## 3. Goals (Objetivos)

- [ ] 🟡 G-01: Ligar na máquina virtual (OVMF) e no Vaio real (firmware Sony R0220DD) a partir da mesma pasta da partição EFI.
- [ ] 🟡 G-02: Entregar ao núcleo uma passagem de boot válida (spec passagem-de-boot).
- [ ] 🟡 G-03: Em qualquer falha antes do salto, deixar uma mensagem legível na tela e no diário, sem travar em silêncio.

**Métricas de sucesso:**
| Métrica | Baseline atual | Target | Prazo |
|---------|---------------|--------|-------|
| 🟡 Boots na máquina virtual em que o carregador chega ao salto para o núcleo | 0 | 10 de 10 (100%) | fechamento do marco 1 |
| 🟡 Tempo do início do carregador até o salto, na máquina virtual por emulação | não medido | ≤ 3 s | fechamento do marco 1 |
| 🟡 Boots no Vaio real em que o carregador chega ao salto | 0 | ≥ 1 | fechamento do marco 1 |

---

## 4. Non-Goals (Fora do Escopo)

- 🟡 NG-01: Menu de escolha, tempo de espera ou múltiplos núcleos.
- 🟡 NG-02: Secure Boot, assinatura do binário e verificação criptográfica do núcleo.
- 🟡 NG-03: Gravar na NVRAM, criar variáveis UEFI ou alterar a ordem de boot.
- 🟡 NG-04: Montar uma tabela de páginas própria. O marco 1 herda o mapeamento identidade do firmware.
- 🟡 NG-05: Ler o núcleo de outra partição ou disco que não o do próprio carregador.

---

## 5. Usuários e Personas

**Usuário primário:** 🟡 o agente desenvolvedor, que liga o carregador na máquina virtual pela bancada e lê o diário.
**Usuário secundário:** 🟡 o criador, que escolhe o iagOS no Vaio real e vê o resultado na tela.

**Jornada atual (sem a feature):**
1. 🟡 Não há o que ligar. O menu do Vaio só oferece o Ubuntu.

**Jornada futura (com a feature):**
1. 🟡 O firmware lança `iagos.efi`.
2. 🟡 O carregador escreve o sinal de vida, carrega o núcleo e salta.
3. 🟡 Em falha, a tela e o diário dizem em que passo e por quê.

---

## 6. Requisitos Funcionais

### 6.1 Requisitos Principais

| ID | Requisito | Prioridade | Critério de Aceite |
|----|-----------|-----------|-------------------|
| RF-01 | 🟡 O sistema deve produzir o carregador como aplicativo UEFI PE32+ para x86_64 (alvo `x86_64-unknown-uefi`), com o nome de arquivo `iagos.efi`. | Must | O arquivo gerado é aceito e executado pelo OVMF. |
| RF-02 | 🟡 Ao iniciar, o carregador deve escrever pela saída de texto do firmware (ConOut) a linha `IAGOS:CARREGADOR:INICIO`, seguida da versão do iagOS. | Must | A linha aparece no diário serial da máquina virtual. |
| RF-03 | 🟡 O carregador deve localizar o núcleo pelo nome `nucleo.elf` na mesma pasta de onde ele próprio foi lançado, descoberta pelo protocolo de imagem carregada, e não por caminho fixo. | Must | Funciona tanto em `\EFI\BOOT\` (máquina virtual) quanto em `\EFI\iagOS\` (Vaio). |
| RF-04 | 🟡 O carregador deve validar que o núcleo é um ELF64 executável para x86_64, little-endian, com ao menos um segmento `PT_LOAD`, e recusar qualquer outro arquivo com falha `nucleo-invalido`. | Must | Teste unitário do validador com arquivos ELF de 32 bits, de outra arquitetura e truncados. |
| RF-05 | 🟡 O carregador deve copiar cada segmento `PT_LOAD` para o endereço físico pedido no ELF, reservando essas páginas ao firmware como `LoaderData`, e zerar a parte do segmento além do conteúdo do arquivo (`.bss`). | Must | Na máquina virtual, o núcleo roda e as variáveis estáticas zeradas começam em zero. |
| RF-06 | 🟡 O carregador deve obter o quadro de vídeo pelo protocolo GOP no modo que o firmware já entregou, sem trocar de modo, e aceitar só os formatos `Rgb8` e `Bgr8`. | Must | No diário da máquina virtual aparecem resolução e formato. Formato diferente gera falha `formato-de-video-nao-suportado`. |
| RF-07 | 🟡 Antes de sair dos serviços de boot, o carregador deve pintar o fundo da tela com a cor de fundo do iagOS, como sinal de vida visível também no hardware real sem porta serial. | Should | Com o núcleo no modo `trava` (spec bancada), a foto da tela mostra o fundo na cor definida. |
| RF-08 | 🟡 O carregador deve reservar 64 KiB para a pilha do núcleo e memória para a passagem de boot e o mapa de memória, com folga de pelo menos 8 regiões. | Must | A passagem informa uma pilha de 65536 bytes. |
| RF-09 | 🟡 O carregador deve sair dos serviços de boot obtendo o mapa de memória mais recente e, se o firmware recusar por mapa desatualizado, deve repetir a obtenção e a saída até 3 vezes antes de falhar com `saida-dos-servicos-falhou`. | Must | Teste na máquina virtual chega ao núcleo. A contagem de tentativas fica registrada na passagem ou no diário. |
| RF-10 | 🟡 Depois da saída, o carregador deve preencher a passagem de boot, trocar para a pilha do núcleo e saltar para o ponto de entrada do ELF com a convenção `sysv64`, passando o endereço da passagem. | Must | O núcleo recebe e valida a passagem (spec passagem-de-boot, RF-06). |
| RF-11 | 🟡 Em qualquer falha antes da saída dos serviços de boot, o carregador deve escrever `IAGOS:BOOT:FALHA:<motivo>` pela ConOut, esperar 10 s para a mensagem poder ser lida na tela real e devolver o controle ao firmware com status de erro. | Must | Sem `nucleo.elf` na pasta, o diário mostra `IAGOS:BOOT:FALHA:nucleo-ausente` e o QEMU volta ao gerenciador de boot do OVMF. |
| RF-12 | 🟡 Todo uso da crate `uefi`, ou de qualquer outra biblioteca externa, deve ficar confinado a um único módulo de fronteira do carregador. Fora dele, o carregador usa só tipos do iagOS. | Must | Inspeção: `grep` por `uefi::` fora do módulo de fronteira não encontra nada. |

### 6.2 Fluxo Principal (Happy Path)

1. 🟡 O firmware lança `iagos.efi`.
2. 🟡 O carregador escreve `IAGOS:CARREGADOR:INICIO` e a versão.
3. 🟡 O carregador lê `nucleo.elf` da própria pasta, valida e copia os segmentos.
4. 🟡 O carregador obtém o quadro de vídeo, pinta o fundo e reserva a pilha e a passagem.
5. 🟡 O carregador sai dos serviços de boot, preenche a passagem e salta para o núcleo.
6. 🟡 Resultado: o núcleo assume a máquina com uma passagem válida.

### 6.3 Fluxos Alternativos

**Fluxo Alternativo A, núcleo ausente ou inválido:**
1. 🟡 O carregador não encontra `nucleo.elf` ou o valida como inválido.
2. 🟡 O carregador escreve a marca de falha, espera 10 s e devolve o controle ao firmware.

**Fluxo Alternativo B, endereço do núcleo ocupado:**
1. 🟡 O firmware recusa reservar o endereço físico pedido por um segmento.
2. 🟡 O carregador falha com `endereco-do-nucleo-ocupado`, informando o endereço no diário.

---

## 7. Requisitos Não-Funcionais

| ID | Requisito | Valor alvo | Observação |
|----|-----------|-----------|------------|
| RNF-01 | 🟡 Desempenho | ≤ 3 s do início ao salto, na máquina virtual por emulação TCG | Parte do orçamento de 30 s do ciclo. |
| RNF-02 | 🟡 Tamanho do binário | ≤ 512 KiB em modo release | A partição EFI do Vaio tem 1 GB; o limite existe para reduzir o tempo de cópia e de leitura. |
| RNF-03 | 🟡 Segurança do disco | 0 escritas em disco pelo carregador | O carregador só lê arquivos. |
| RNF-04 | 🟡 Isolamento | Bibliotecas externas só no módulo de fronteira | Decisão 0009. |

---

## 8. Design e Interface

**Componentes afetados:** 🟡 partição EFI (leitura), quadro de vídeo, saída de texto do firmware, passagem de boot.

**Comportamento esperado:**
🟡 Na máquina virtual, a saída de texto do firmware vai para a porta serial, e o agente lê tudo no diário. No Vaio real, a mesma saída vai para a tela. O fundo pintado no RF-07 é a prova visual de que o carregador rodou.

**Estados da UI:**
- 🟡 Estado vazio: não se aplica.
- 🟡 Estado de carregamento: linhas `IAGOS:CARREGADOR:*` pela ConOut.
- 🟡 Estado de erro: `IAGOS:BOOT:FALHA:<motivo>` na tela e no diário, por 10 s, e retorno ao firmware.
- 🟡 Estado de sucesso: fundo pintado e controle entregue ao núcleo.

---

## 9. Modelo de Dados

**Entidades novas ou modificadas:**

```
Arquivos na partição EFI, pasta do carregador {
  iagos.efi     // este carregador
  nucleo.elf    // núcleo, ELF64 x86_64
}
```

🟡 A passagem de boot está definida na spec passagem-de-boot.

**Migrações necessárias:** 🟡 Não.

---

## 10. Integrações e Dependências

| Dependência | Tipo | Impacto se indisponível |
|-------------|------|------------------------|
| 🟡 Firmware UEFI 2.x (OVMF na máquina virtual, Sony R0220DD no Vaio) | Obrigatória | Sem firmware UEFI o carregador não roda. |
| 🟡 Protocolo GOP do firmware | Obrigatória | Sem GOP, falha `video-indisponivel`. |
| 🟡 Crate `uefi` (licença MPL-2.0) | Opcional, atrás do módulo de fronteira | Se descartada, o módulo de fronteira passa a ter as definições escritas à mão. |
| 🟡 Leitor de ELF | Obrigatória | Escrito no próprio iagOS, ou crate isolada no módulo de fronteira (ver OQ-02). |

---

## 11. Edge Cases e Tratamento de Erros

| Cenário | Trigger | Comportamento esperado |
|---------|---------|----------------------|
| 🟡 EC-01: Núcleo ausente | Falta `nucleo.elf` na pasta | Falha `nucleo-ausente`, espera 10 s, retorno ao firmware. |
| 🟡 EC-02: Núcleo inválido | ELF truncado, de 32 bits ou de outra arquitetura | Falha `nucleo-invalido`. |
| 🟡 EC-03: Endereço ocupado | Firmware recusa reservar o endereço de um segmento | Falha `endereco-do-nucleo-ocupado`, com o endereço no diário. |
| 🟡 EC-04: Sem GOP | Firmware sem saída gráfica | Falha `video-indisponivel`. |
| 🟡 EC-05: Formato de pixel não suportado | GOP em `Bitmask` ou `BltOnly` | Falha `formato-de-video-nao-suportado`. |
| 🟡 EC-06: Mapa de memória desatualizado na saída | O firmware altera o mapa entre a obtenção e a saída | Até 3 tentativas, depois falha `saida-dos-servicos-falhou`. Como a ConOut pode já estar indisponível, a falha é escrita diretamente na porta serial COM1. |
| 🟡 EC-07: Pasta sem permissão de leitura ou sistema de arquivos corrompido | Erro de leitura do firmware | Falha `leitura-do-nucleo-falhou`, com o status do firmware. |

---

## 12. Segurança e Privacidade

- 🟡 **Autenticação:** não se aplica. Quem lança o carregador é o firmware.
- 🟡 **Autorização:** não se aplica.
- 🟡 **Dados sensíveis:** nenhum. O carregador não grava em disco nem na NVRAM.
- 🟡 **Auditoria:** cada boot deixa o rastro `IAGOS:CARREGADOR:*` no diário.

---

## 13. Plano de Rollout

- 🟡 **Estratégia:** primeiro só na máquina virtual, pela bancada. O hardware real vem depois, pelo componente instalacao-no-vaio.
- 🟡 **Como reverter (rollback):** na máquina virtual, reverter o commit. No Vaio, apagar a pasta `\EFI\iagOS\` (procedimento da spec instalacao-no-vaio).
- 🟡 **Monitoramento pós-deploy:** a bancada confere as marcas no diário a cada boot.

---

## 14. Open Questions

| # | Pergunta | Impacto | Dono | Prazo |
|---|---------|---------|------|-------|
| 🟡 OQ-01 | O endereço físico de carga do núcleo (por exemplo, 0x200000) fica livre tanto no OVMF quanto no firmware do Vaio? Se não ficar, o núcleo precisa ser relocável. | Alto | agente (reversa-plan, investigação) | antes do to-do |
| 🟡 OQ-02 | O leitor de ELF é escrito no iagOS ou vem de uma crate isolada? | Baixo | agente (reversa-plan) | antes do to-do |

---

## 15. Decisões Tomadas (Decision Log)

| Decisão | Alternativas consideradas | Racional |
|---------|--------------------------|---------|
| 🟡 Núcleo como arquivo separado (`nucleo.elf`) | Núcleo embutido no binário do carregador | Separar mantém carregador e núcleo independentes e prepara a troca do núcleo sem refazer o carregador. |
| 🟡 Localizar o núcleo pela pasta do próprio carregador | Caminho fixo `\EFI\iagOS\nucleo.elf` | O mesmo binário funciona em `\EFI\BOOT\` na máquina virtual e em `\EFI\iagOS\` no Vaio. |
| 🟡 Manter o modo de vídeo entregue pelo firmware | Escolher a maior resolução | Menos risco no firmware de 2013, que é a premissa 2 do PRD. |

---

## Apêndice

### Referências
- `_reversa_sdd/prd.md`; spec `passagem-de-boot.md`.
- Especificação UEFI 2.x: Boot Services, `ExitBootServices`, Graphics Output Protocol, Loaded Image Protocol.

### Histórico de Revisões
| Versão | Data | Autor | Mudanças |
|--------|------|-------|---------|
| 1.0 | 2026-11-30 | reversa-spec-sdd | Criação inicial |

---

## Relatório de avaliação

🟡 Score: **94.0/100**, em 2 iteração(ões), pelo `spec_scorer.py` em 2026-11-30T21:06:59-03:00.

Observação: os apontamentos restantes do avaliador são falsos positivos. «Sujeito explícito» só reconhece a expressão literal «o sistema», e os requisitos usam sujeitos mais precisos (o carregador, o núcleo, a bancada). Na passagem de boot, os «marcadores não preenchidos» são o tipo `[u8; 8]` do modelo de dados.

```
============================================================
  SPEC QUALITY REPORT
  Arquivo: _reversa_sdd/sdd/carregador-uefi.md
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
