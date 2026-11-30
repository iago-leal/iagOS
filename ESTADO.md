# Quadro do iagOS

<!-- quadro: https://claude.ai/artifact/U6zjUfRToBQ7k21vEzdbRS -->

O iagOS é um sistema operacional completo em Rust, feito para agentes de IA e humanos conviverem
com fluidez, ao modo do JARVIS. É um projeto original, não uma distribuição Linux. Por enquanto tem a fundação do repositório e nenhum código próprio.

## Próximos passos

- você | antes do marco 1 | Dizer o tipo do SSD e o modelo do PC | define o adaptador e confirma o UEFI
- você | antes do marco 1 | Guardar o que quiser do Ubuntu do SSD | o SSD será apagado
- agora | próxima sessão | Especificar o marco 1 | requisitos e especificação pelo Reversa
- depois | após a especificação | Construir o marco 1 | carregador, núcleo mínimo e olhos do agente

## Depende de você

### Dizer o tipo do SSD e o modelo do PC
selo: você
Se o SSD é de cabo, parecido com um HD de notebook, ou em forma de régua, encaixado na placa.
E o modelo do PC, ou pelo menos o ano. Isso define o adaptador para ligar o SSD ao Mac e
confirma que o PC liga do jeito moderno.

### Guardar o que quiser do Ubuntu do SSD
selo: você
O Ubuntu do SSD será apagado para dar lugar ao iagOS. Copie antes o que quiser manter.
Tire também o HD corrompido de dentro do PC.

## Em andamento

## Falta entregar

### Marco 1: o iagOS liga e diz o próprio nome
selo: neutro
- Liga na máquina virtual do Mac e escreve «iagOS» na tela.
- O agente enxerga: lê o diário, vê a foto da tela e confere sozinho se o boot deu certo.
- Liga também no PC de testes, pelo SSD, e escreve o nome na tela de verdade.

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

<!-- commits:inicio -->
- 2026-11-30 · 301a325 · Registra que o iagOS é projeto original, não distribuição Linux
- 2026-11-30 · fe54a69 · Registra a identidade do iagOS
- 2026-11-30 · 41e2fae · Cria o quadro do projeto
<!-- commits:fim -->
