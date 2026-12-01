# Vigia de regressão: 002-instalacao-no-vaio

Feature greenfield: ainda não houve extração de código, portanto não há regras 🟢 para vigiar. A tabela principal fica vazia.

## Itens vigiados

| ID | Origem (arquivo, seção) | Regra esperada após mudança | Tipo de verificação | Sinal de violação |
|---|---|---|---|---|

## Observações

Sem peso de regressão. São os requisitos 🟡 implementados nesta feature (de `requirements.md`, seções 4 e 5, com origem em `_reversa_sdd/sdd/instalacao-no-vaio.md`). Ganham peso quando uma extração `/reversa` sobre o código novo os confirmar como 🟢.

| ID | Requisito | Onde está no código | Como se confere hoje |
|---|---|---|---|
| O001 | RN-01: só grava em `EFI/iagOS`; `EFI/ubuntu`, `EFI/BOOT` e a NVRAM só são lidas | `bancada/src/vaio/instalar.rs`, `remover.rs`, `real.rs` | Testes `todo_destino_fica_na_pasta_do_iagos_ou_e_a_raiz` e `cenario_9_instalar_e_remover_volta_ao_que_era` |
| O002 | RN-02 e RF-02: identidade pelo UUID `4599-11D6` e pelo PTUUID `2356be1a-…`, nunca pelo nome do dispositivo | `bancada/src/vaio/mod.rs` (`conferir`) | Teste `cenario_4_identidade_diferente` |
| O003 | RN-03 e RF-03: quadro com disco, partição, origens com hash e comandos exatos; só grava com `INSTALAR` ou `REMOVER` | `bancada/src/vaio/instalar.rs`, `remover.rs`, `mod.rs` (`perguntar`) | Testes `cenario_3_resposta_diferente_nao_grava` e `resposta_diferente_nao_apaga` |
| O004 | RN-04, RF-04 e RF-06: fotografia de antes gravada antes do primeiro comando; diferença fora da pasta ou na NVRAM é falha, com a orientação de não reiniciar | `bancada/src/vaio/mod.rs` (`gravar_entre_fotografias`), `fotografia.rs` | Teste `cenario_6_diferenca_fora_da_pasta` |
| O005 | RN-05 e RF-13: só instala o que acabou de ligar na máquina virtual, no mesmo comando | `bancada/src/vaio/mod.rs` (`ligar_antes`), `bancada/src/ciclo.rs` | `cargo bancada vaio instalar --ensaio <pasta>` mostra `VEREDITO: sucesso` antes do quadro, com os hashes dos binários que ligaram |
| O006 | RN-06 e RF-09: a senha nunca é lida, nem aparece em argumento ou na saída; sem autorização, só lista os comandos | `bancada/src/sistema.rs` (`preparar`), `vaio/real.rs`, `vaio/mod.rs` (`sem_autorizacao`) | Testes `o_arquivo_da_senha_vira_entrada_e_nao_argumento` e `cenario_11_sem_autorizacao`; `cargo bancada vaio instalar < /dev/null` sem `sudo -v` |
| O007 | RN-07 e RF-12: o ensaio só aceita pasta dentro de `target/` ou da pasta temporária, resolvida, e nunca usa `sudo` | `bancada/src/vaio/ensaio.rs` | Testes `recusa_a_particao_de_verdade_e_atalhos_para_fora` e `recusa_os_resultados_da_bancada` |
| O008 | RF-01: `investigar` só lê e grava `investigacao.txt` com todas as seções | `bancada/src/vaio/investigar.rs` | Teste `cenario_1_relatorio_completo_e_nada_muda`; `cargo bancada vaio investigar` |
| O009 | RF-05: copia só os dois arquivos, descarrega para o disco e confere os hashes com a origem | `bancada/src/vaio/instalar.rs` | Teste `cenario_7_copia_que_nao_confere` |
| O010 | RF-07: `remover` apaga só `EFI/iagOS`, arquivo por arquivo; sem a pasta, não pergunta | `bancada/src/vaio/remover.rs` | Testes `cenario_9_…` e `cenario_10_nada_a_remover_nao_pergunta` |
| O011 | RF-08: roteiro do teste real pelo console do GRUB, impresso e gravado em `roteiro.txt` | `bancada/src/vaio/roteiro.rs` | Teste `traz_os_comandos_da_premissa_e_o_uuid` |
| O012 | RF-10: recusa antes da confirmação sem montagem (com o comando de montagem) ou com menos de 2 MiB livres | `bancada/src/vaio/mod.rs`, `instalar.rs` | Teste `cenario_5_sem_montagem_ou_sem_espaco` |
| O013 | RF-11: instalação por cima mostra o hash antigo e o novo | `bancada/src/vaio/instalar.rs` | Teste `cenario_8_instalacao_por_cima` |
| O014 | Isolamento: programas do sistema só em `bancada/src/sistema.rs`; nenhuma biblioteca nova | `bancada/src/sistema.rs`, `bancada/Cargo.toml` | `grep -rn 'Command::new' bancada/src/vaio` vazio; `Cargo.toml` sem dependência nova |
| O015 | RF-14 (não entregue): o teste real no Vaio, com a foto do criador | Passo do criador | Pendente: `cargo bancada vaio instalar`, com autorização, e o roteiro |

## Histórico de re-extrações

Vazio. Será preenchido quando o `/reversa` rodar sobre o código novo.

## Arquivadas

Vazia.
