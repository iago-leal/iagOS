# iagOS

O iagOS é um sistema operacional completo, escrito inteiramente em Rust, da mesma categoria do
Linux e do Windows. Foi concebido para a convivência harmônica entre agentes de IA e humanos, de
modo que a interação entre eles seja fluida: o sistema atua como um assistente ao modo do JARVIS,
com controle total dos componentes da máquina por meio do Rust.

O iagOS não é uma distribuição Linux nem deve virar uma: é um projeto original. O Linux é
inspiração por ser um projeto independente, de apelo comercial fortíssimo, que ganhou o mundo;
não é base de código nem núcleo a reaproveitar.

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
4. **Discos reais.** Gravar em disco a partir desta máquina apaga dados. Antes de cada
   gravação, mostre ao usuário o disco encontrado, com nome e tamanho, e só grave depois da
   confirmação dele. Testes de rotina rodam na máquina virtual (decisão 0005).
5. **Memória do agente.** A memória automática do Claude, fora do repositório, serve só para
   preferências pessoais do usuário. Fato do projeto vai para uma das camadas acima.

## Ferramentas

- **Reversa** (engenharia reversa e ciclo de specs): quando o usuário digitar `/reversa`, a
  palavra `reversa` sozinha ou outro comando `/reversa-*`, leia `docs/agentes/reversa.md` e
  siga-o.
