# 0009. Bibliotecas de terceiros, sem acoplamento

- **Data:** 2026-11-30
- **Status:** vigente
- **Complementa:** 0004 (projeto original) e 0005, item 2 (carregador próprio)

## Decisão

1. O iagOS pode usar bibliotecas de terceiros, como as crates do Rust.
2. Nenhuma delas pode acoplar o sistema: cada biblioteca fica atrás de uma interface própria do
   iagOS, confinada a um módulo de fronteira. O resto do código conversa só com os tipos do
   iagOS e nunca com os tipos da biblioteca.
3. Trocar ou remover uma biblioteca tem de exigir mudança só no módulo de fronteira dela.

## Contexto e motivo

Regra dada pelo usuário em 2026-11-30, durante a ideação do marco 1, ao ser perguntado se usar
a crate `uefi` feriria o «carregador próprio» ou o «projeto original». Bibliotecas poupam
trabalho que não distingue o iagOS, como descrever as interfaces do firmware. O isolamento
mantém o projeto dono da própria arquitetura.

## Consequências

- O carregador pode usar a crate `uefi`, desde que ela não apareça fora do módulo de fronteira
  do carregador.
- Uma biblioteca que não se deixe isolar dessa forma não entra.
