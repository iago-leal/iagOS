# 0008. A bancada passa ao Ubuntu interno do Vaio

- **Data:** 2026-11-30
- **Status:** vigente
- **Substitui em parte:** 0006, itens 1 e 2, na parte que põe o desenvolvimento e o carregador
  do iagOS no SSD portátil

## Decisão

1. O desenvolvimento acontece no Ubuntu 24.04 instalado no disco interno do Vaio (SSD Kingston
   de 480 GB). Lá rodam o código, a compilação, o agente e a máquina virtual.
2. O carregador do iagOS entra numa pasta própria, `\EFI\iagOS\`, na partição de boot (EFI)
   desse disco interno, ao lado da pasta do Ubuntu, que não é tocada.
3. O SSD portátil fica fora do projeto: o iagOS não grava nele, nem na partição EFI, nem no
   Ubuntu dele. A partição de dados «SSD Iago» pode servir para trocar arquivos.

## Contexto e motivo

A sessão de trabalho de 2026-11-30 foi aberta no Ubuntu interno, e não no do SSD, como previa a
decisão 0006. O Ubuntu interno já tem a rede, o Bluetooth e o áudio do Vaio configurados, e o
SSD continua sendo o sistema portátil do usuário, que dá boot em outros PCs. Manter o iagOS
longe dele evita arriscar esse sistema. O resto da decisão 0006 continua valendo: o Ubuntu
fica, o iagOS entra ao lado dele, e gravação em disco feita pelo próprio iagOS é testada num
disco separado.

## Consequências

- Gravar na partição EFI interna é gravar em disco real: vale a regra 4 do `AGENTS.md`.
- Para entrar neste Ubuntu, o Vaio liga com o SSD portátil desconectado, porque o firmware dá
  boot primeiro pelo USB.
- Como o iagOS aparece no menu de boot fica para quando o carregador existir. A ordem de boot
  gravada no firmware (NVRAM) não se altera sem autorização expressa do usuário.
