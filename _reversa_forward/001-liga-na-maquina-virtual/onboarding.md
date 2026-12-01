# Como testar pela primeira vez: 001-liga-na-maquina-virtual

Pré-requisitos, já instalados nesta máquina: Rust pelo rustup (com os alvos `x86_64-unknown-uefi` e `x86_64-unknown-none`), QEMU e OVMF (`/usr/share/OVMF/`).

1. Abrir um terminal na raiz do repositório e carregar o Rust: `. ~/.cargo/env`
2. Rodar os testes unitários: `cargo test --workspace`
   - Esperado: 148 testes, nenhum com falha (51 da bancada, 40 do carregador, 45 do núcleo e 12 da passagem).
3. Ligar o iagOS na máquina virtual: `cargo bancada ligar`
   - Esperado: as linhas `compilando`, `ligando`, `aguardando diário`, `diário:`, `foto:` e `registro:`; a última linha é `VEREDITO: sucesso` e o código de saída é 0.
   - Tempo medido nesta máquina, sem aceleração: cerca de 4,4 s no total, dos quais 3,3 s são o boot. A primeira execução demora mais, porque compila tudo.
4. Ver o resultado na pasta `target/bancada/ultima/`:
   - `tela.png`: fundo escuro, «iagOS» no centro.
   - `diario.txt`: a última linha é `IAGOS:BOOT:OK`.
   - `veredito.json`: resultado, tempos, aceleração usada e o commit.
   - `compilacao.txt`: a saída do compilador.
5. Provar que a bancada acusa falha: `cargo bancada testar-falhas`
   - Esperado: um bloco por modo de quebra (`panico`, `trava`, `sem-nucleo`), o resumo com `ok` nas três linhas, a linha `TESTAR-FALHAS: aprovado` e código 0.
   - Leva cerca de 30 s, porque o modo `trava` espera os 20 s do tempo limite.
6. Se os desenhos da fonte mudarem de propósito: `cargo bancada referencia`, conferir a foto e o caminho mostrados e digitar `GRAVAR`. Qualquer outra resposta deixa a referência como está e o comando sai com código 1.

Códigos de saída do `ligar`: 0 é sucesso, 1 é falha do iagOS, 2 é tempo esgotado e 3 é erro de ambiente (por exemplo, `erro-de-ambiente referencia-ausente` quando falta `bancada/referencia/tela-1280x800.png`).

Nada disto toca em disco real: tudo é gravado em `target/`.
