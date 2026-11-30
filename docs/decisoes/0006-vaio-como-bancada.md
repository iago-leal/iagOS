# 0006. O Vaio como bancada, com o iagOS ao lado do Ubuntu

- **Data:** 2026-11-30
- **Status:** vigente
- **Substitui em parte:** 0005, item 3, na parte em que o iagOS tomaria o lugar do Ubuntu no SSD

## Decisão

1. O desenvolvimento passa a acontecer no Ubuntu do SSD portátil, ligado ao Sony Vaio. Lá rodam
   o código, a compilação, o agente e a máquina virtual, que no Vaio dispensa a tradução de
   arquitetura.
2. O Ubuntu fica. O carregador do iagOS entra numa pasta própria da partição de boot (EFI) do
   SSD, e o menu de boot do Vaio oferece os dois sistemas.
3. A partição de dados «SSD Iago» não é tocada.

## Contexto e motivo

Desenvolver no próprio Vaio dá máquina virtual rápida e teste no hardware real com um
reinício, sem apagar nada. O resto da decisão 0005 continua valendo: x86_64, carregador
próprio, olhos do agente e máquina virtual na rotina.

## Consequências

- Enquanto o iagOS só lê discos, ele não ameaça o Ubuntu nem os dados. Quando ele passar a
  gravar em disco, essa gravação é testada num disco separado, como um pendrive, até prova em
  contrário.
- Gravar na partição EFI é gravar em disco real: vale a regra 4 do `AGENTS.md`.
