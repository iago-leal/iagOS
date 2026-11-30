# Quadro do iagOS

<!-- quadro: https://claude.ai/artifact/U6zjUfRToBQ7k21vEzdbRS -->

O iagOS é um sistema operacional completo em Rust, feito para agentes de IA e humanos conviverem
com fluidez, ao modo do JARVIS. É um projeto original, não uma distribuição Linux. Por enquanto tem a fundação do repositório e nenhum código próprio.

## Próximos passos

- agente | agora | Preparar a bancada | instalar Rust e QEMU no Ubuntu interno do Vaio
- agora | próxima sessão | Especificar o marco 1 | requisitos e especificação pelo Reversa
- depois | após a especificação | Construir o marco 1 | carregador, núcleo mínimo e olhos do agente

## Depende de você

## Em andamento

## Falta entregar

### Marco 1: o iagOS liga e diz o próprio nome
selo: neutro
- Liga na máquina virtual do Vaio e escreve «iagOS» na tela.
- O agente enxerga: lê o diário, vê a foto da tela e confere sozinho se o boot deu certo.
- Aparece no menu de boot do Vaio, ao lado do Ubuntu, e escreve o nome na tela de verdade.

## Entregue

### Fundação do repositório
selo: ok
id: 2026-11-30
- Reversa 1.3.6 instalado.
- Repositório público no GitHub, com licença MIT.
- Memória do agente em camadas: constituição, estado, decisões e ferramentas.
- Identidade do projeto registrada: sistema operacional em Rust para IA e humanos.
- Limite registrado: projeto original, não uma distribuição Linux.
- Caminho do boot decidido: PCs comuns, carregador próprio, máquina virtual no dia a dia e SSD no PC real.
- O Vaio vira a bancada: o Ubuntu fica, e o iagOS entra ao lado dele no menu de boot.
- A bancada fica no Ubuntu interno do Vaio, e o iagOS entra na partição EFI interna.

### Sessão de trabalho no Vaio
selo: ok
id: 2026-11-30-vaio
- Repositório clonado no Ubuntu interno do Vaio, com o Claude Code aberto nele.
- Hardware conhecido desde 2026-10-05: Sony VAIO SVF14N13CXB, Core i5-4200U, 7 GiB de RAM, UEFI com Secure Boot desligado.
- O SSD portátil fica fora do projeto.

<!-- commits:inicio -->
- 2026-11-30 · 0519b1d · Passa a bancada ao Ubuntu interno do Vaio
- 2026-11-30 · 36734b7 · Versiona a skill do quadro no repositório, para o Ubuntu do Vaio usá-la
- 2026-11-30 · b8b9dfc · Corrige: o Vaio não tem HD corrompido
- 2026-11-30 · 37451bd · Faz do Vaio a bancada, com o iagOS ao lado do Ubuntu
- 2026-11-30 · c7b70ea · Decide a base de boot e os olhos do agente
- 2026-11-30 · 301a325 · Registra que o iagOS é projeto original, não distribuição Linux
- 2026-11-30 · fe54a69 · Registra a identidade do iagOS
- 2026-11-30 · 41e2fae · Cria o quadro do projeto
<!-- commits:fim -->
