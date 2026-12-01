# Dúvidas viradas em premissa: 002-instalacao-no-vaio

Execução autônoma, modo «não parar». Nenhuma destas dúvidas foi perguntada; cada uma virou premissa no `roadmap.md`, seção 4. Revise e, se discordar, diga qual mudar.

| # | Dúvida | Premissa adotada | Como rever |
|---|--------|------------------|------------|
| 1 | Como o criador lança o `\EFI\iagOS\iagos.efi` no Vaio (OQ-01)? | P-01: pelo console do GRUB, com `chainloader`. Não grava nada fora de `\EFI\iagOS\`. | Se preferir uma entrada fixa no menu do GRUB, autorize a gravação em `/etc/grub.d/40_custom` e o `update-grub`; isso pede uma decisão nova, porque sai do escopo da 0008. |
| 2 | Qual tecla abre o menu de boot do firmware Sony R0220DD (OQ-02)? | P-02: não é preciso. Esc no boot abre o GRUB, que basta para a premissa 1. | Se o Esc não abrir o GRUB no teste real, diga o que apareceu; o roteiro muda. |
| 3 | O endereço 0x200000 está livre no firmware do Vaio (herdada da 001)? | P-03: sim, como no OVMF. | O teste real responde. Se aparecer `IAGOS:BOOT:FALHA:endereco-do-nucleo-ocupado`, o carregador precisa escolher o endereço em tempo de execução, o que é outra feature. |

Questões técnicas resolvidas pelo plano, sem depender do usuário: onde fica o código (módulo `vaio` da bancada), como calcular o SHA-256 (código próprio), como o ensaio é isolado (pasta dentro de `target/` ou da pasta temporária, com o caminho resolvido), como o `sudo` recebe a senha (arquivo entregue como entrada padrão, sem leitura pela bancada) e quais comandos gravam (`mkdir`, `cp`, `rm` e `rmdir`, sem `rm -r`).
