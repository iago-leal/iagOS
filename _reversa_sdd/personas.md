# Personas e Jornadas

> Selo 🟡 PLANEJADO em todos os itens.

## Persona 1: o agente desenvolvedor
- **Perfil:** 🟡 Agente de IA que desenvolve o iagOS numa sessão do Claude Code e precisa ligar, enxergar e conferir o sistema sem ajuda.
- **Contexto:** 🟡 Trabalha no Ubuntu interno do Vaio, entre uma mudança de código e outra. O problema aparece sempre que ele precisa saber se a mudança quebrou o boot.
- **Nível técnico:** 🟡 Avançado, em Rust, UEFI e x86_64. Enxerga o iagOS pelos canais do QEMU (diário serial, foto da tela pelo monitor e teclas enviadas por programa), sem depender da interface gráfica do Ubuntu. No hardware real fica cego e depende do criador.
- **Dor principal:** 🟡 Sem um ciclo automático de compilar, ligar e conferir, trabalha às cegas e depende do criador olhar a tela a cada tentativa.
- **Objetivo final:** 🟡 Evoluir o iagOS com segurança e autonomia, sem depender de alguém olhar a tela a cada tentativa.

### Jornada principal
1. 🟡 Alterar o código do carregador ou do núcleo.
2. 🟡 Rodar, com um único comando, o ciclo de compilar, montar a imagem e ligar a máquina virtual sem janela.
3. 🟡 Ler o diário serial até a marca de sucesso, a marca de falha ou o fim do tempo limite.
4. 🟡 Conferir a foto da tela tirada ao fim do boot.
5. 🟡 Receber o veredito automático, de sucesso ou falha, com o motivo e o trecho relevante do diário.
6. 🟡 Corrigir e repetir, ou registrar o avanço e fazer o commit.

---

## Persona 2: o criador
- **Perfil:** 🟡 Criador e dono do iagOS. Testa os marcos no Vaio real e autoriza as gravações em disco.
- **Contexto:** 🟡 Acompanha o projeto pelo quadro e pela conversa, no Vaio ou à distância. Entra em cena nos marcos, para testar no hardware real e autorizar gravações.
- **Nível técnico:** 🟡 Intermediário. Conhece bem Linux, discos e boot, e delega ao agente o código de baixo nível.
- **Dor principal:** 🟡 Ainda não vê o iagOS existir. Testar no hardware real não pode pôr em risco o Ubuntu nem os dados.
- **Objetivo final:** 🟡 Ver o iagOS existir e crescer como sistema próprio, com o Ubuntu e os dados sempre intactos.

### Jornada principal
1. 🟡 Ver no quadro que um marco está pronto para o teste no hardware real.
2. 🟡 Conferir o disco e o comando mostrados pelo agente e autorizar a cópia do carregador para a partição EFI interna.
3. 🟡 Reiniciar o Vaio e escolher «iagOS» no menu de boot.
4. 🟡 Ver «iagOS» escrito na tela e fotografá-la para o agente.
5. 🟡 Reiniciar e confirmar que o Ubuntu continua ligando normalmente.

---
Gerado por reversa-researcher em 2026-11-30T20:55:14-03:00
Fonte: ideation.md
