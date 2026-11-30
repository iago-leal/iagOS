# 0005. Base de boot e olhos do agente

- **Data:** 2026-11-30
- **Status:** vigente

## Decisões

1. **Arquitetura inicial: x86_64.** O iagOS nasce para PCs comuns. Outras arquiteturas, como
   ARM, ficam para depois.
2. **Carregador de boot próprio, em Rust, sobre UEFI.** Nada de carregador pronto: o primeiro
   código que o computador executa já é do iagOS.
3. **Rotina na máquina virtual, marcos no computador real.** O dia a dia roda no QEMU, no Mac.
   Cada marco é levado ao PC de testes do usuário, ligando pelo SSD dedicado, que substitui o
   Ubuntu instalado nele.
4. **Olhos do agente.** O agente acompanha o iagOS pela máquina virtual, por três canais:
   - o diário, isto é, a saída da porta serial gravada em arquivo;
   - a foto da tela, tirada pelo monitor do QEMU;
   - as mãos, ou seja, teclas e cliques enviados por programa ao QEMU.

   Cada boot de teste termina com uma marca no diário que diz se deu certo, para que a
   verificação seja automática.
5. **«De dentro para fora».** No plano imediato, significa construir do núcleo para as bordas:
   boot, memória, tarefas, dispositivos, terminal e agente. Desenvolver o iagOS de dentro dele
   mesmo, compilando-o nele próprio, é um marco distante, registrado para não se perder.

## Contexto e motivo

O desenvolvimento acontece num Mac M1, que não roda o iagOS. A máquina virtual dá ciclos de
segundos e erros sem custo. O hardware real revela cedo o que ela esconde. x86_64 cobre os
computadores que o iagOS quer alcançar. O carregador próprio mantém o projeto original e todo
em Rust desde o primeiro instante (decisões 0003 e 0004), a custo baixo, porque o UEFI já
entrega memória e tela organizadas.

## Consequências

- Gravar num disco real a partir do Mac apaga dados. Antes de cada gravação, o agente mostra ao
  usuário o disco encontrado, com nome e tamanho, e só grava depois da confirmação.
- O HD corrompido sai do PC de testes antes do primeiro boot.
