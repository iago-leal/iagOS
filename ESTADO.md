# Quadro do iagOS

<!-- quadro: https://claude.ai/artifact/U6zjUfRToBQ7k21vEzdbRS -->

O iagOS é um sistema operacional completo em Rust, feito para agentes de IA e humanos conviverem
com fluidez, ao modo do JARVIS. É um projeto original, não uma distribuição Linux. Já liga na máquina virtual e escreve o próprio nome na tela; a ferramenta que o põe no Vaio está pronta e espera você.

## Próximos passos

- você | quando puder | Revisar o código do marco 1 e autorizar o commit | nada foi enviado ao GitHub ainda
- você | quando quiser | Instalar o iagOS no Vaio e testar o boot | a ferramenta mostra tudo antes e só grava com a sua palavra
- você | antes do teste | Conferir a imagem de referência e o desenho das letras | o agente gravou a primeira sozinho
- você | quando puder | Ligar a virtualização na BIOS | deixa a máquina virtual bem mais rápida

## Depende de você

### Revisar o código do marco 1 e autorizar o commit
selo: você
Tudo o que foi feito nas duas etapas está só neste computador, sem commit. Leia o resumo da
sessão, olhe o que quiser e diga «pode commitar» (e, se quiser, «pode enviar ao GitHub»).

### Instalar o iagOS no Vaio e testar o boot
selo: você
Com o notebook na tomada: no terminal, `sudo -v`, depois `cargo bancada vaio instalar`. Confira
o quadro (disco Kingston de 480 GB, só a pasta EFI/iagOS) e digite INSTALAR. Siga o roteiro
impresso: reiniciar, Esc para abrir o GRUB, tecla c, três linhas, e fotografar a tela. Para
desfazer: `cargo bancada vaio remover`.

### Conferir a imagem de referência e o desenho das letras
selo: você
O agente desenhou as letras e gravou a primeira foto de referência da tela. Abra
`bancada/referencia/tela-1280x800.png` e diga se o «iagOS» está como você quer.

### Ligar a virtualização na BIOS do Vaio
selo: você
Opcional, mas recomendado. Com o Vaio desligado, apertar o botão ASSIST e escolher «Start BIOS
setup». Em Advanced, pôr «Intel Virtualization Technology» em Enabled, salvar e sair. Sem isso,
a máquina virtual funciona, só que mais devagar.

## Em andamento

## Falta entregar

### Marco 1: o iagOS liga no Vaio de verdade
selo: neutro
- Aparece pelo GRUB do Ubuntu, ao lado dele, e escreve o nome na tela de verdade.
- Fecha com a sua foto da tela e o Ubuntu ligando normalmente depois.
- Depende do teste que está em «Depende de você».

## Entregue

### Ferramenta de instalação no Vaio
selo: ok
id: feature 002 · 2026-12-01
- `cargo bancada vaio investigar`, `instalar` e `remover`.
- Só grava na pasta EFI/iagOS, depois de mostrar o disco e os comandos e de você digitar a palavra.
- Fotografa a partição e a ordem de boot antes e depois; qualquer mudança fora da pasta é acusada.
- Testada numa cópia da partição; no Vaio, só leu. A partição e a ordem de boot seguem intactas.
- O caminho de boot previsto é o console do GRUB; ainda sem prova no Vaio.

### Marco 1 na máquina virtual: o iagOS liga e diz o nome
selo: ok
id: feature 001 · 2026-11-30
- Carregador próprio, núcleo e a passagem entre os dois, tudo em Rust.
- Liga na máquina virtual e escreve «iagOS» na tela em cerca de 4 s.
- O agente enxerga sozinho: lê o diário, fotografa a tela e compara com a referência.
- Pânico, travamento e núcleo ausente são acusados (`cargo bancada testar-falhas`).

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
- Bibliotecas de terceiros permitidas, sempre atrás de interface própria do iagOS.

### Sessão de trabalho no Vaio
selo: ok
id: 2026-11-30-vaio
- Repositório clonado no Ubuntu interno do Vaio, com o Claude Code aberto nele.
- Hardware conhecido desde 2026-10-05: Sony VAIO SVF14N13CXB, Core i5-4200U, 7 GiB de RAM, UEFI com Secure Boot desligado.
- O SSD portátil fica fora do projeto.
- Bancada pronta: Rust 1.100.1 com os alvos de carregador e de núcleo, QEMU 10.2.1 e firmware UEFI para a máquina virtual.
- Teste feito: o firmware UEFI liga na máquina virtual e escreve no diário.
- Envio ao GitHub ligado neste Ubuntu.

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
