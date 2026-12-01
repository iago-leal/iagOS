# Como testar pela primeira vez: 002-instalacao-no-vaio

## Pré-requisitos

- O mesmo ambiente da feature 001: Rust, QEMU e OVMF, com `cargo bancada ligar` dando `VEREDITO: sucesso`.
- Para o ensaio, nada mais. Para a investigação real, a partição EFI montada em `/boot/efi`.

## Passos

1. Rodar os testes.

   ```
   cargo test --workspace
   ```

   Esperado: nenhum teste falha.

2. Investigar a máquina real. É só leitura e não pede senha.

   ```
   cargo bancada vaio investigar
   ```

   Esperado: `target/bancada/vaio/investigacao.txt` com o disco Kingston de 480 GB, a partição `4599-11D6`, os arquivos com hash, a NVRAM, o firmware `R0220DD` e o Secure Boot desabilitado. Última linha: `VEREDITO: investigado`. Medido em 2026-12-01: 8 arquivos fotografados em cerca de 0,7 s.

3. Montar uma pasta de ensaio com uma cópia da partição de verdade (leitura da partição, gravação só em `target/`).

   ```
   mkdir -p target/ensaio-vaio
   cp -r /boot/efi/EFI target/ensaio-vaio/
   ```

4. Instalar no ensaio.

   ```
   echo INSTALAR | cargo bancada vaio instalar --ensaio target/ensaio-vaio
   ```

   Esperado: o iagOS liga na máquina virtual (`VEREDITO: sucesso` no meio da saída), o quadro aparece marcado com `ENSAIO`, a saída passa por `fotografando`, `copiando` e `conferindo`, diz «0 diferenças», traz o roteiro e termina com `VEREDITO: instalado [ENSAIO]`. Medido: cerca de 6,5 s no total, quase todo na máquina virtual. Em `target/ensaio-vaio/EFI/iagOS/` ficam `iagos.efi` e `nucleo.elf`. Em `target/bancada/vaio-ensaio/` ficam `antes.txt`, `depois.txt` e `roteiro.txt`.

5. Responder outra coisa.

   ```
   echo sim | cargo bancada vaio instalar --ensaio target/ensaio-vaio
   ```

   Esperado: nada é gravado; `VEREDITO: cancelado [ENSAIO]`, código 1.

6. Remover no ensaio.

   ```
   echo REMOVER | cargo bancada vaio remover --ensaio target/ensaio-vaio
   ```

   Esperado: `EFI/iagOS` some, «0 diferenças», `VEREDITO: removido [ENSAIO]`. Rodar de novo dá `VEREDITO: nada-a-remover [ENSAIO]`, código 0, sem perguntar nada.

7. Tentar o ensaio fora do lugar.

   ```
   cargo bancada vaio investigar --ensaio /boot/efi
   ```

   Esperado: `VEREDITO: erro-de-uso ensaio-fora-do-lugar [ENSAIO]`, código 3, nada gravado. Um atalho dentro de `target/` que aponte para `/boot/efi` é recusado do mesmo jeito.

8. Pedir a instalação real sem autorização de administrador (não grava nada).

   ```
   cargo bancada vaio instalar < /dev/null
   ```

   Esperado: liga na máquina virtual, mostra o quadro com o disco e os comandos exatos, avisa «sem autorização de administrador: nada foi gravado», lista os comandos um por linha e termina com `VEREDITO: recusado sem-autorizacao`, código 1.

## Códigos de saída

| Código | Significado |
|--------|-------------|
| 0 | Feito, ou nada a remover. |
| 1 | Recusa (`recusado <motivo>`: partição não montada, identidade diferente, espaço insuficiente, sem autorização), cancelamento (`cancelado`) ou falha (`falha <motivo>`: diferença fora da pasta, cópia que não confere, gravação interrompida, remoção incompleta). |
| 2 | Só em `instalar`: a máquina virtual esgotou o tempo. |
| 3 | Erro de uso ou de ambiente. |

Em `instalar`, se a máquina virtual não ligar o iagOS, o código e a última linha são os do veredito dela.

## Instalação de verdade

`cargo bancada vaio instalar`, sem `--ensaio`, grava na partição EFI do disco interno. Esse passo é do criador: a ferramenta mostra o disco, com nome e tamanho, e os comandos exatos, e só grava depois da palavra `INSTALAR`. O poder de administrador vem de `sudo -v`, digitado antes no mesmo terminal, ou de `--arquivo-da-senha <arquivo>`, que a bancada entrega ao `sudo` sem ler. Antes dele, a bancada deve passar em `cargo bancada ligar` 10 vezes seguidas e em `cargo bancada testar-falhas`. O notebook precisa estar na tomada: a bateria não segura uma queda de energia.
