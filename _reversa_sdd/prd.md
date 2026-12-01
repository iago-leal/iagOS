# PRD: iagOS, marco 1: o iagOS liga e diz o próprio nome

> Selo 🟡 PLANEJADO. Documento gerado a partir de ideation + personas.

**Versão:** 1.0
**Data:** 2026-11-30T20:59:35-03:00
**Autor:** reversa-drafter
**Status:** rascunho

---

## 1. Problema

🟡 Ainda não existe nenhum código do iagOS rodando, e sem isso nada mais pode ser construído nem verificado. Sem um ciclo automático de compilar, ligar e conferir na máquina virtual, o agente trabalha às cegas e depende do criador olhar a tela a cada tentativa. As frentes seguintes (memória, tarefas, dispositivos, terminal e agente, na ordem «de dentro para fora» da decisão 0005) dependem desse esqueleto e desses olhos.

### Quem sente
- 🟡 **O agente desenvolvedor**, cada vez que muda o código e precisa saber se o boot quebrou.
- 🟡 **O criador**, que ainda não vê o iagOS existir e precisa testar no Vaio real sem pôr em risco o Ubuntu e os dados.

---

## 2. Personas-alvo

🟡 Referência completa em [`personas.md`](./personas.md). Resumo:

- **O agente desenvolvedor**: 🟡 agente de IA que desenvolve o iagOS no Ubuntu interno do Vaio. Enxerga pelos canais do QEMU (diário serial, foto da tela, teclas por programa). Dor: sem ciclo automático, trabalha às cegas.
- **O criador**: 🟡 dono do projeto, com nível intermediário em Linux, discos e boot. Testa os marcos no Vaio e autoriza gravações. Dor: ainda não vê o iagOS existir, e o teste real não pode arriscar o Ubuntu.

---

## 3. Métricas de sucesso

| Métrica | Unidade | Alvo | Prazo |
|---|---|---|---|
| 🟡 Duração do ciclo compilar + ligar + conferir na máquina virtual, sem VT-x (emulação TCG), com o código já compilado uma vez | segundos | ≤ 30 | ao fechar o marco 1 |
| 🟡 Boots seguidos na máquina virtual com marca de sucesso no diário e foto da tela salva | boots | 10 de 10 | ao fechar o marco 1 |
| 🟡 Boots quebrados de propósito em que a verificação acusa falha, sem travar | % | 100 | ao fechar o marco 1 |
| 🟡 Boots no Vaio real, escolhidos pelo menu, que escrevem «iagOS» na tela | boots | ≥ 1 | ao fechar o marco 1 |
| 🟡 Boots do Ubuntu bem-sucedidos depois do teste no Vaio real | boots | ≥ 1, sem nenhuma diferença no Ubuntu | ao fechar o marco 1 |

---

## 4. Escopo (in)

- 🟡 **Carregador próprio em Rust, sobre UEFI** (alvo `x86_64-unknown-uefi`), instalável em `\EFI\iagOS\` da partição EFI. Ele carrega o núcleo, obtém o quadro de vídeo do firmware (GOP) e o mapa de memória, sai dos serviços de boot e entrega o controle ao núcleo.
- 🟡 **Núcleo mínimo em Rust** (alvo `x86_64-unknown-none`), que recebe do carregador as informações de boot e escreve «iagOS» na tela, pelo quadro de vídeo, e no diário, pela porta serial.
- 🟡 **Interface própria de passagem de boot** entre carregador e núcleo, com tipos do iagOS, sem expor tipos de biblioteca (decisão 0009).
- 🟡 **Escrita de texto na tela** com uma fonte de mapa de bits própria do iagOS, o bastante para escrever o nome.
- 🟡 **Diário com marcas legíveis por programa:** uma marca de sucesso ao fim do boot e uma marca de falha, com motivo, em caso de pânico ou erro.
- 🟡 **Ferramenta de bancada em Rust**, de um comando só, que compila o carregador e o núcleo, monta a partição EFI da máquina virtual, liga o QEMU sem janela com o firmware OVMF, grava o diário em arquivo, tira a foto da tela pelo monitor do QEMU, aplica um tempo limite e devolve o veredito (sucesso ou falha, com o motivo e o trecho do diário que importa) e o código de saída.
- 🟡 **Teste de falso positivo:** uma forma reproduzível de quebrar o boot de propósito, para provar que a verificação acusa a falha.
- 🟡 **Procedimento de teste no Vaio real:** a ferramenta mostra o disco, a partição EFI e os comandos de cópia antes de qualquer gravação, e só grava com confirmação (regra 4 do `AGENTS.md`). Inclui um roteiro para o criador escolher o iagOS no menu de boot, fotografar a tela e confirmar que o Ubuntu continua ligando.
- 🟡 **Investigação do menu de boot do Vaio:** descobrir como o firmware Sony R0220DD oferece um `.efi` fora do Ubuntu, sem gravar na NVRAM.

---

## 5. Não-objetivos (out)

- 🟡 Gerenciar memória (paginação própria, alocador) além do mínimo que o boot exige.
- 🟡 Interrupções, tarefas, teclado e qualquer driver próprio, inclusive o de vídeo. A escrita usa só o quadro de vídeo que o firmware entrega (GOP).
- 🟡 Ler ou gravar discos pelo próprio iagOS.
- 🟡 Secure Boot e assinatura do carregador.
- 🟡 Registrar o iagOS na NVRAM ou alterar a ordem de boot.
- 🟡 O assistente de IA dentro do sistema.
- 🟡 Outras arquiteturas além de x86_64.
- 🟡 Qualquer uso do SSD portátil, que fica fora do projeto (decisão 0008).

---

## 6. Restrições

| Tipo | Descrição |
|---|---|
| 🟡 Técnica | Tudo em Rust (decisão 0003). Projeto original, não distribuição Linux nem cópia de núcleo existente (0004). x86_64, carregador próprio sobre UEFI, máquina virtual no dia a dia (0005). Bancada no Ubuntu interno do Vaio, com o carregador em `\EFI\iagOS\` da partição EFI interna e a pasta do Ubuntu intocada (0008). Bibliotecas de terceiros só atrás de interface própria, sem acoplamento (0009). Ferramentas instaladas: Rust 1.100.1 com alvos `x86_64-unknown-uefi` e `x86_64-unknown-none`, QEMU 10.2.1 e OVMF. VT-x desligado na BIOS: a máquina virtual roda por emulação (TCG). |
| 🟡 Segurança | Gravar na partição EFI interna é gravar em disco real: mostrar o disco (nome e tamanho) e pedir confirmação antes de cada gravação. NVRAM e ordem de boot não se alteram sem autorização expressa. O Ubuntu e os dados não podem ser afetados. |
| 🟡 Prazo | Sem prazo; avança no ritmo das sessões. |
| 🟡 Compliance | Licença MIT do repositório. Bibliotecas de terceiros precisam ter licença compatível com a MIT. |
| 🟡 Orçamento | Nenhum custo além das ferramentas livres já instaladas. |

---

## 7. Dependências externas

- 🟡 **Firmware OVMF** (pacote `ovmf` do Ubuntu), que faz o papel do UEFI na máquina virtual.
- 🟡 **QEMU** (`qemu-system-x86_64`): máquina virtual, monitor para a foto da tela e porta serial para o diário.
- 🟡 **Firmware UEFI do Vaio** (Sony, BIOS R0220DD, de 2013), para o boot real.
- 🟡 **Crates do Rust** que forem usadas, como a `uefi`, sempre isoladas (decisão 0009).

---

## 8. Riscos

| Risco | Impacto | Probabilidade | Mitigação proposta |
|---|---|---|---|
| 🟡 O firmware do Vaio não oferece no menu um `.efi` fora dos caminhos conhecidos sem registro na NVRAM | alto | média | Investigar o menu do firmware antes de gravar. Alternativas, todas com autorização do criador: entrada no GRUB do Ubuntu que encadeia o carregador, ou registro na NVRAM. |
| 🟡 O quadro de vídeo do firmware (GOP) da Intel HD do Vaio não fica utilizável depois da saída dos serviços de boot | alto | baixa | Ler a resolução, o formato de pixel e o passo de linha informados pelo GOP, sem supor valores. Escrever na tela antes de sair dos serviços de boot, como sinal de vida do carregador. |
| 🟡 O ciclo por emulação, sem VT-x, passa dos 30 s | médio | média | Usar uma partição EFI montada como pasta pelo QEMU, sem gerar imagem de disco, e reduzir a memória da máquina virtual. Recomendar ao criador ligar o VT-x na BIOS. |
| 🟡 Uma biblioteca de terceiros não se deixa isolar atrás de interface própria | médio | baixa | Confinar a crate ao módulo de fronteira do carregador. Se não for possível, escrever à mão as definições necessárias. |
| 🟡 Falso positivo: a marca de sucesso aparece mesmo com o boot quebrado, ou a verificação trava | alto | baixa | Marca exclusiva, emitida só no fim do caminho feliz. Tempo limite rígido. Teste de quebra proposital na própria bancada. |
| 🟡 A cópia para a partição EFI interna afeta o boot do Ubuntu | alto | baixa | Gravar só dentro de `\EFI\iagOS\`, conferir antes e depois por hash a pasta do Ubuntu, e não tocar na NVRAM. |
| 🟡 No Vaio real não há porta serial, e o agente fica cego | médio | alta (certo) | A tela é o olho no hardware real: o criador fotografa e entrega ao agente. O núcleo tolera a ausência da porta serial. |

---

## 9. Critérios de aceite (alto nível)

- 🟡 **Dado** o código do iagOS no repositório, **Quando** o agente roda o comando da bancada, **Então** a máquina virtual liga sem janela, o diário termina com a marca de sucesso, a foto da tela mostra «iagOS» e o comando sai com código 0 em até 30 s.
- 🟡 **Dado** um boot quebrado de propósito, **Quando** o agente roda o mesmo comando, **Então** a bancada acusa falha, com motivo e trecho do diário, e sai com código diferente de 0 dentro do tempo limite.
- 🟡 **Dado** o carregador copiado para `\EFI\iagOS\` da partição EFI interna, depois da confirmação do criador, **Quando** o criador reinicia o Vaio e escolhe «iagOS» no menu de boot, **Então** a tela mostra «iagOS».
- 🟡 **Dado** o teste no Vaio real concluído, **Quando** o criador reinicia e escolhe o Ubuntu, **Então** o Ubuntu liga normalmente, e a pasta `\EFI\ubuntu\` e a NVRAM estão iguais às de antes do teste.

---

## Pendências de cobertura

🟡 Nenhuma seção ficou `[INDEFINIDO]`. A validar durante o marco: as premissas 1 e 2 do `ideation.md` (menu de boot do Vaio e quadro de vídeo depois da saída dos serviços de boot).

---

Gerado por reversa-drafter em 2026-11-30T20:59:35-03:00
Fontes: ideation.md, personas.md
