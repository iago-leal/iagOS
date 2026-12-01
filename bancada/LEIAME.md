# bancada

Os olhos do agente (decisão 0005): compila o carregador e o núcleo, liga o iagOS numa máquina
virtual QEMU sem janela, lê o diário da porta serial, fotografa a tela e dá o veredito.

- `cargo bancada ligar`: liga e termina com `VEREDITO: ...` (código 0, 1, 2 ou 3).
- `cargo bancada testar-falhas`: prova que pânico, travamento e núcleo ausente são acusados.
- `cargo bancada referencia`: grava a imagem de referência, depois de confirmação digitada.
- `cargo bancada vaio <investigar|instalar|remover>`: leva o iagOS à partição EFI interna do Vaio,
  só em `EFI/iagOS`, com quadro, palavra digitada (`INSTALAR` ou `REMOVER`) e fotografias da
  partição e da NVRAM antes e depois. Com `--ensaio <pasta>`, uma pasta dentro de `target/` faz o
  papel da partição. Resultados em `target/bancada/vaio/` e `target/bancada/vaio-ensaio/`.
  Especificação: `_reversa_sdd/sdd/instalacao-no-vaio.md`.

Cada execução fica em `target/bancada/<data-hora>-<pid>/`, com o atalho `target/bancada/ultima`.
A imagem de referência fica em `referencia/tela-1280x800.png`.

As bibliotecas de terceiros ficam cada uma num módulo de fronteira (decisão 0009): `png` em
`src/imagem.rs` e `ctrlc` em `src/sinais.rs`. Os programas do sistema que o `vaio` usa (`findmnt`,
`lsblk`, `efibootmgr -v`, `sudo`, `mkdir`, `cp`, `rm`, `rmdir`, `sync`) só são lançados em
`src/sistema.rs`; o SHA-256 é próprio (`src/sha256.rs`).

Especificação: `_reversa_sdd/sdd/bancada.md`.

Testes: `cargo test -p bancada`.
