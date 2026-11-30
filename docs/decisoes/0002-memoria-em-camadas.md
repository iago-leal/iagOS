# 0002. Memória do agente em camadas

- **Data:** 2026-11-30
- **Status:** vigente

## Decisão

A memória do agente divide-se pela frequência com que muda:

1. `AGENTS.md`: só o imutável (identidade, regras, mapa das camadas). O `CLAUDE.md` contém
   apenas `@AGENTS.md`.
2. `ESTADO.md`: o estado mutável do projeto, no formato da skill `quadro`.
3. `docs/decisoes/`: uma decisão por arquivo, nunca editada depois de commitada.
4. `docs/agentes/`: instruções de cada ferramenta; hoje, `reversa.md`.

## Contexto e motivo

Misturar estado e regra num arquivo só faz o agente tratar como lei o que já mudou, ou apagar
como estado o que era lei. O texto do Reversa saiu do `AGENTS.md` porque muda a cada versão da
ferramenta e porque o instalador acompanha o `CLAUDE.md` original por hash.

O `AGENTS.md` cita as outras camadas por caminho, e não por `@arquivo`, porque o Codex lê o
`AGENTS.md` como texto e não segue essa inclusão, que é recurso do Claude Code.

## Consequências

- Mudança no `AGENTS.md` exige uma decisão registrada aqui.
- Fatos do projeto não vão para a memória automática do Claude, que fica fora do repositório.
