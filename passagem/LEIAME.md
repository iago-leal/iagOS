# passagem

O contrato entre o carregador e o núcleo do iagOS: a `PassagemDeBoot`, que leva ao núcleo o quadro
de vídeo, o mapa de memória e a pilha. Depende só de `core`, para servir aos dois lados.

Especificação: `_reversa_sdd/sdd/passagem-de-boot.md`.

Testes: `cargo test -p passagem`.
