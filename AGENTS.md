# iagOS

<!-- A DEFINIR pelo Iago: o que é o iagOS, em duas ou três frases, com o propósito e o que ele não deve virar. -->

Este arquivo guarda só o que é imutável no projeto. Estado, andamento e pendências vivem no
`ESTADO.md`; o motivo de cada escolha, em `docs/decisoes/`.

## Onde fica a memória

Leia cada camada no momento indicado. As referências abaixo são por caminho, e não por
`@arquivo`, para valerem tanto no Claude Code quanto no Codex.

| Camada | Arquivo | Muda? | Quando ler |
|---|---|---|---|
| Constituição | `AGENTS.md` | Raramente, só por decisão registrada | Sempre |
| Estado | `ESTADO.md` | A cada tarefa | No início de cada sessão |
| Decisões | `docs/decisoes/NNNN-*.md` | Nunca; cresce por acréscimo | Antes de propor desfazer ou mudar algo estabelecido |
| Ferramentas | `docs/agentes/*.md` | Com a versão de cada ferramenta | Ao usar a ferramenta |

## Regras

1. **Estado.** Ao fim de cada tarefa, atualize o `ESTADO.md`. Nada que mude com o tempo entra
   neste arquivo.
2. **Decisões.** Um arquivo em `docs/decisoes/` não se edita depois de commitado. Para mudar de
   rumo, crie uma decisão nova que cite a anterior como substituída. Toda mudança neste
   `AGENTS.md` nasce de uma decisão registrada.
3. **Código fora das pastas do Reversa.** Antes de criar, modificar ou apagar qualquer arquivo
   fora de `.reversa/`, `_reversa_sdd/`, `_reversa_docs/`, `_reversa_forward/`, `_reversa_bugs/`
   e `_reversa_refactor/`, leia `.reversa/reversa-config.json` e obedeça à política descrita em
   `docs/agentes/reversa.md`, seção «Regra não-negociável». Esse arquivo de configuração só o
   usuário altera; pedido na conversa não é liberação.
4. **Memória do agente.** A memória automática do Claude, fora do repositório, serve só para
   preferências pessoais do usuário. Fato do projeto vai para uma das camadas acima.

## Ferramentas

- **Reversa** (engenharia reversa e ciclo de specs): quando o usuário digitar `/reversa`, a
  palavra `reversa` sozinha ou outro comando `/reversa-*`, leia `docs/agentes/reversa.md` e
  siga-o.
