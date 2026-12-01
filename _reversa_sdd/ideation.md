# Ideation, iagOS: marco 1, o iagOS liga e diz o próprio nome

> Selo 🟡 PLANEJADO em todos os itens, sujeito a validação.

## Brief original
Especificar o marco 1 do iagOS: o iagOS liga e diz o próprio nome. Primeiro na máquina virtual QEMU do Vaio, com os olhos do agente (diário serial, foto da tela e marca de sucesso no diário); depois no menu de boot do Vaio, a partir da partição EFI interna. Base: decisões 0003 a 0008 em docs/decisoes/.

## Problema
🟡 Ainda não existe nenhum código do iagOS rodando, e sem isso nada mais pode ser construído nem verificado. Quem sente:
- o usuário, criador do projeto, que quer ver o sistema existir;
- o agente de IA, que precisa de um ciclo automático de compilar, ligar e conferir na máquina virtual. Sem esse ciclo, ele trabalha às cegas em núcleo e memória, e depende do usuário olhar a tela a cada tentativa.

O momento é agora, antes de qualquer outra frente: memória, tarefas e dispositivos dependem desse esqueleto e desses olhos.

## Valor entregue
🟡 Depois do marco 1, o agente consegue mudar o código do iagOS, ligá-lo na máquina virtual e saber sozinho, em segundos, se deu certo. O usuário consegue escolher «iagOS» no menu de boot do Vaio e vê-lo escrever o próprio nome na tela de verdade.

## Alternativas existentes
🟡
- **Carregadores prontos (GRUB, Limine, crate `bootloader`):** levariam o núcleo ao ar mais rápido, mas a decisão 0005 exige carregador próprio. O primeiro código executado precisa ser do iagOS.
- **Tutoriais e núcleos de exemplo (por exemplo, «Writing an OS in Rust»):** servem de referência de estudo, mas copiar a estrutura deles iria contra a decisão 0004, que exige um projeto original.
- **Testar só no hardware real:** cada tentativa exigiria reiniciar o Vaio e olhar a tela. O agente ficaria cego e o ciclo levaria minutos, em vez de segundos.
- **Máquina virtual com janela, sem os olhos do agente:** serve ao usuário, mas não permite a verificação automática.

## Público-alvo (bruto)
🟡 O usuário principal é o agente de IA que desenvolve o iagOS, porque ele precisa ligar, enxergar e conferir o sistema sem ajuda. O secundário é o usuário, criador e dono do projeto: ele testa os marcos no Vaio real e quer ver o iagOS existir.

## Métricas de sucesso
🟡
1. **Velocidade do ciclo:** compilar, ligar na máquina virtual e conferir em até 30 s, mesmo sem a virtualização por hardware (VT-x) ligada.
2. **Confiabilidade dos olhos:** em 10 boots seguidos, os 10 terminam com a marca de sucesso no diário e com a foto da tela salva.
3. **Ausência de falso positivo:** com o boot quebrado de propósito, a verificação acusa a falha em 100 % dos casos, com tempo limite e sem travar.
4. **Hardware real:** 1 boot do Vaio pelo menu escreve «iagOS» na tela, e o Ubuntu continua ligando normalmente depois.

## Premissas a validar
🟡
1. **O firmware do Vaio aceita o carregador do iagOS sem mexer na ordem de boot.** É uma BIOS Sony de 2013 (R0220DD). Se ela só ligar caminhos fixos ou só listar o que está gravado na NVRAM, o iagOS terá de entrar pelo GRUB do Ubuntu ou por um registro na NVRAM. As duas saídas exigem autorização do usuário.
2. **A tela do UEFI continua utilizável depois que o iagOS assume a máquina.** O plano é escrever no quadro de vídeo entregue pelo firmware (GOP). Se a Intel HD (Haswell) não entregar um quadro usável, escrever na tela real exige um controlador de vídeo próprio, que vai muito além do marco 1. O Vaio não tem porta serial, então no hardware real a tela é o único olho.
3. **Cada biblioteca de terceiros pode ficar isolada atrás de uma interface própria do iagOS.** Regra dada pelo usuário em 2026-11-30: bibliotecas de terceiros são permitidas, desde que não acoplem o sistema a nenhuma delas. Por exemplo, a crate `uefi` fica confinada a um módulo de fronteira do carregador, e o resto do código vê só tipos do iagOS. A validar: se o isolamento custa pouco o bastante para valer em toda a base.

## Notas
🟡
- A regra das bibliotecas de terceiros é fato do projeto e deve virar decisão registrada (próxima livre: 0009), por exigência da regra 2 do `AGENTS.md`.
- A virtualização por hardware (VT-x) está desligada na BIOS do Vaio em 2026-11-30, e a máquina virtual roda por emulação (TCG). A métrica 1 foi fixada para esse cenário.
- Na máquina virtual, o diário é a porta serial gravada em arquivo. No Vaio real não há porta serial.
- Gravar na partição EFI interna é gravar em disco real: vale a regra 4 do `AGENTS.md`. A NVRAM não se altera sem autorização expressa (decisão 0008).

---
Gerado por reversa-ideator em 2026-11-30T20:49:24-03:00
Fonte: newproject-brief.md
