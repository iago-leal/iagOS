# Dúvidas viradas em premissa: 001-liga-na-maquina-virtual

Execução autônoma, modo «não parar». Nenhuma destas dúvidas foi perguntada; cada uma virou premissa no `roadmap.md`, seção 4. Revise e, se discordar, diga qual mudar.

| # | Dúvida | Premissa adotada | Como rever |
|---|--------|------------------|------------|
| 1 | Quem desenha os 95 glifos da fonte? (`_reversa_sdd/sdd/nucleo-minimo.md`, OQ-01) | P-01: o agente desenha; o criador revisa pela foto e pelo código. | Olhar `target/bancada/ultima/tela.png` e `nucleo/src/fonte.rs`. Para trocar um desenho: editar a grade do glifo e rodar `cargo bancada referencia`. |
| 2 | O endereço físico de carga do núcleo (0x200000) está livre no firmware do Vaio? (`_reversa_sdd/sdd/carregador-uefi.md`, OQ-01) | P-02: está livre, como no OVMF. | Só o boot real responde (feature 002). Se estiver ocupado, o carregador mostra `IAGOS:BOOT:FALHA:endereco-do-nucleo-ocupado` e devolve o controle ao firmware, sem dano. |

Questões técnicas resolvidas pelo plano, sem depender do usuário: pacote próprio para a passagem (D-02), leitor de ELF próprio (D-03), resolução de 1280×800 e foto em PNG direto do monitor (D-09), disco `virtio-blk` somente de leitura (D-08).
