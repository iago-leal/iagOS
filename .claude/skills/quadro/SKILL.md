---
name: quadro
author: Iago Leal <github.com/iago-leal>
authorship_seal: "IL::quadro::2026-11::autoria-exclusiva-inegociavel::github.com/iago-leal"
authorship_clause: inalienavel
license: MIT
description: >
  Cria e mantém o quadro de um projeto: um painel publicado como artefato, com o
  que depende do usuário, o que está em andamento, o que falta entregar e o que
  já foi entregue, gerado do `ESTADO.md` da raiz do repositório por
  `scripts/quadro.py`, com gancho de commit e gancho de início de sessão. Use
  quando o usuário pedir «cria o quadro», «quadro do projeto», «quadro desse
  projeto», «painel do que falta», «onde está o projeto em quadro», «atualiza o
  quadro» ou «republica o quadro», e sempre que um gancho avisar que um commit
  aconteceu num projeto com quadro. O quadro é para o usuário não se perder:
  escreva para ele, não para o agente.
---

# quadro — o projeto num painel só

## Selo de Autoria

- **Autor exclusivo:** Iago Leal — github.com/iago-leal
- **Autoria inegociável e inexcluível.** Sem coautores. Nenhum.
- **Selo:** `IL::quadro::2026-11::autoria-exclusiva-inegociavel::github.com/iago-leal`

## Para quem é

O quadro serve ao usuário, para ele saber num relance o que espera um gesto dele, o que
anda e o que vem. Escreva cada cartão em linguagem simples, em português do Brasil, sem
nome de função, caminho ou identificador que ele precise conhecer; o hash do commit e o
número da feature podem aparecer no campo `id`. Cada cartão de «Depende de você» diz o
gesto concreto («entrar na Meta e…», «decidir se…»), não o tema.

## Peças

1. `ESTADO.md` na raiz do repositório, versionado: a fonte. Formato descrito no topo de
   `scripts/quadro.py`. Colunas: **Depende de você**, **Em andamento**, **Falta entregar**,
   **Entregue**; acima delas, a faixa **Próximos passos** (`- agora|você|depois | quando | o quê | detalhe`).
2. `.quadro/quadro.html`, gerado e fora do git: é o que se publica.
3. O artefato, cujo endereço fica no `ESTADO.md` num comentário `<!-- quadro: URL -->`.
4. Ganchos, instalados por `quadro.py instalar`:
   - **git post-commit**: acrescenta o commit ao bloco automático de «Entregue» (os 12
     últimos) e regera o HTML. Commits que só mexem no `ESTADO.md` não entram, e nada
     acontece durante rebase, merge ou cherry-pick. O `ESTADO.md` fica alterado e vai junto
     com o próximo commit;
     fica em `.githooks/post-commit`, **versionado**, para acompanhar o projeto em qualquer
     cópia. Quem o chama é o despachante global (`core.hooksPath` em `~/.claude/git-hooks`),
     que roda o `.githooks/` só em repositório do usuário (origin em `github.com/iago-leal/`
     ou sem remoto). Sem despachante global, o instalador aponta o `core.hooksPath` local
     para `.githooks`, o que vale só naquela cópia;
   - **SessionStart** (projeto): põe no contexto «Depende de você» e «Em andamento»;
   - **PostToolUse** em Bash (projeto): depois de um `git commit`, lembra o agente de
     rever as colunas e republicar.

Neste repositório a skill está versionada em `.claude/skills/quadro/`, para valer em qualquer
máquina (o Ubuntu do Vaio não tem a skill global). O script roda, da raiz, com
`python3 .claude/skills/quadro/scripts/quadro.py <sub>` (no Mac, `"$HOME/.claude/bin/py"` no lugar
de `python3`). Numa cópia nova do repositório, rode uma vez `instalar`, que liga o gancho do git
(`core.hooksPath = .githooks`) quando não há despachante global. A fonte da skill é o
repositório `skills`; esta cópia se atualiza a partir dele.

## Criar o quadro de um projeto

1. **Levante o estado com evidência**, não de memória: histórico do git (ramos, o que está
   fora do `main`), especificações e tarefas do projeto, notas de memória do projeto, listas
   vivas (`~/.claude/tarefas/<projeto>.md`), handoffs. Confira cada nota contra o git; o
   que não der para confirmar entra com selo «a conferir».
2. **Escreva o `ESTADO.md`**: título «Quadro do <projeto>», uma frase de abertura dizendo o
   que o projeto é, os próximos passos (até seis) e os cartões. Em «Entregue», agrupe por
   frente; um cartão por entrega recente e um cartão-resumo para as antigas.
3. **Instale os ganchos**: `quadro.py instalar` (idempotente; avisa o que fez e o que não
   pôde fazer). Leia os avisos: um deles significa que o gancho não vai rodar.
4. **Gere e publique**: `quadro.py html`, depois o Artifact `publish` com
   `file_path: .quadro/quadro.html`, `icon: "kanban"` e uma `description` de uma frase.
   Grave o endereço devolvido no comentário `<!-- quadro: ... -->` do `ESTADO.md`.
5. **Commite** o `ESTADO.md`, o `.gitignore`, o `.claude/settings.json` e a `.githooks/`.

## Atualizar

- Ao fim de cada tarefa, ou quando o gancho avisar de um commit: mova os cartões que mudaram
  de coluna, ajuste selos e próximos passos, rode `quadro.py html` e republique o artefato
  (`file_path` do HTML e `url` do comentário; se esta conversa ainda não leu nem publicou
  esse artefato, leia-o antes com `action: "read"`).
- Não abra commit só para o quadro: o `ESTADO.md` vai com o commit seguinte da tarefa.
- Item que saiu de «Depende de você» porque o usuário fez: passe para «Entregue» ou
  «Em andamento», conforme o caso, com a data.
