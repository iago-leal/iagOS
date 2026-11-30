#!/usr/bin/env python3
"""quadro: o ESTADO.md de um projeto vira um painel em HTML, publicado como artefato.

O ESTADO.md é a fonte. Tem um título (`# ...`), um parágrafo de abertura e estas seções:

    ## Próximos passos      linhas «- agora|você|depois | quando | o quê | detalhe»
    ## Depende de você      cartões
    ## Em andamento         cartões
    ## Falta entregar       cartões
    ## Entregue             cartões e o bloco automático dos últimos commits

Cada cartão começa com `### Título`; as linhas seguintes `selo: texto` e `id: texto` são
opcionais; o resto é texto (parágrafos e listas com `- `), com **negrito** e `código`.
O endereço do artefato fica num comentário `<!-- quadro: https://claude.ai/artifact/... -->`.

Subcomandos:
    html      gera .quadro/quadro.html a partir do ESTADO.md
    commit    gancho post-commit do git: registra o commit em «Entregue» e gera o HTML
    sessao    gancho SessionStart: põe no contexto «Depende de você» e «Em andamento»
    lembrete  gancho PostToolUse (Bash): depois de um commit, lembra de rever e republicar
    instalar  instala os três ganchos no projeto atual
"""
from __future__ import annotations

import html
import json
import re
import subprocess
import sys
from datetime import datetime
from pathlib import Path

ESTADO = "ESTADO.md"
SAIDA = Path(".quadro") / "quadro.html"
MARCA = "skills/quadro/scripts/quadro.py"
INICIO, FIM = "<!-- commits:inicio -->", "<!-- commits:fim -->"
MAX_COMMITS = 12
MAX_LINHAS_SESSAO = 40

COLUNAS = (  # (seção no ESTADO.md, classe, selo padrão)
    ("Depende de você", "voce", "s-voce"),
    ("Em andamento", "andamento", "s-acao"),
    ("Falta entregar", "fazer", "s-neutro"),
    ("Entregue", "entregue", "s-ok"),
)
TONS = {"ok": "s-ok", "voce": "s-voce", "você": "s-voce", "acao": "s-acao", "ação": "s-acao",
        "neutro": "s-neutro", "trava": "s-trava"}


# ---------------------------------------------------------------- leitura

def git(*args: str, cwd: Path | None = None) -> str:
    r = subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True)
    return r.stdout.strip() if r.returncode == 0 else ""


def raiz() -> Path:
    topo = git("rev-parse", "--show-toplevel")
    return Path(topo) if topo else Path.cwd()


def secoes(texto: str) -> tuple[str, list[str], dict[str, list[str]]]:
    """Devolve (título, linhas da abertura, {seção: linhas})."""
    titulo, abertura, atual, mapa = "", [], None, {}
    for linha in texto.splitlines():
        if linha.startswith("# ") and not titulo:
            titulo = linha[2:].strip()
        elif linha.startswith("## "):
            atual = linha[3:].strip()
            mapa[atual] = []
        elif atual is None:
            abertura.append(linha)
        else:
            mapa[atual].append(linha)
    return titulo, abertura, mapa


def cartoes(linhas: list[str]) -> list[dict]:
    lista, atual, dentro_commits = [], None, False
    for linha in linhas:
        if linha.strip() == INICIO:
            dentro_commits = True
            continue
        if linha.strip() == FIM:
            dentro_commits = False
            continue
        if dentro_commits:
            continue
        if linha.startswith("### "):
            atual = {"titulo": linha[4:].strip(), "selo": "", "id": "", "tom": "", "corpo": []}
            lista.append(atual)
        elif atual is not None:
            m = re.match(r"^(selo|id|tom):\s*(.*)$", linha)
            if m and not atual["corpo"]:
                atual[m.group(1)] = m.group(2).strip()
            else:
                atual["corpo"].append(linha)
    return lista


def commits_do_bloco(linhas: list[str]) -> list[str]:
    dentro, saida = False, []
    for linha in linhas:
        if linha.strip() == INICIO:
            dentro = True
        elif linha.strip() == FIM:
            dentro = False
        elif dentro and linha.startswith("- "):
            saida.append(linha[2:])
    return saida


def url_do_artefato(texto: str) -> str:
    m = re.search(r"<!--\s*quadro:\s*(\S+)\s*-->", texto)
    return m.group(1) if m else ""


# ---------------------------------------------------------------- HTML

def inline(t: str) -> str:
    t = html.escape(t, quote=False)
    t = re.sub(r"`([^`]+)`", r'<code>\1</code>', t)
    t = re.sub(r"\*\*([^*]+)\*\*", r"<b>\1</b>", t)
    t = re.sub(r"\[([^\]]+)\]\((https?://[^)\s]+)\)", r'<a href="\2" target="_blank" rel="noopener">\1</a>', t)
    return t


def corpo_html(linhas: list[str]) -> str:
    partes, para, itens = [], [], []

    def fecha():
        if para:
            partes.append("<p>" + inline(" ".join(para)) + "</p>")
            para.clear()
        if itens:
            partes.append("<ul>" + "".join(f"<li>{inline(i)}</li>" for i in itens) + "</ul>")
            itens.clear()

    for linha in linhas:
        s = linha.strip()
        if not s or s.startswith("<!--"):
            fecha()
        elif s.startswith("- "):
            if para:
                fecha()
            itens.append(s[2:])
        elif itens and linha.startswith("  "):
            itens[-1] += " " + s
        else:
            if itens:
                fecha()
            para.append(s)
    fecha()
    return "".join(partes)


def cartao_html(c: dict, selo_padrao: str) -> str:
    tom = TONS.get(c["tom"].lower(), selo_padrao) if c["tom"] else selo_padrao
    topo = ""
    if c["id"] or c["selo"]:
        topo = ('<div class="topo">' + (f'<span class="id">{inline(c["id"])}</span>' if c["id"] else "<span></span>")
                + (f'<span class="selo {tom}">{inline(c["selo"])}</span>' if c["selo"] else "") + "</div>")
    return f'<div class="cartao">{topo}<h3>{inline(c["titulo"])}</h3>{corpo_html(c["corpo"])}</div>'


def passos_html(linhas: list[str]) -> str:
    itens = []
    for linha in linhas:
        if not linha.startswith("- "):
            continue
        campos = [x.strip() for x in linha[2:].split("|")]
        campos += [""] * (4 - len(campos))
        tipo, quando, oque, det = campos[:4]
        classe = {"agora": "agora", "você": "voce", "voce": "voce"}.get(tipo.lower(), "")
        itens.append(f'<li class="{classe}"><div class="quando">{inline(quando)}</div>'
                     f'<div class="oque">{inline(oque)}</div><div class="det">{inline(det)}</div></li>')
    if not itens:
        return ""
    n = len(itens)
    return f"""<section class="fluxo" aria-labelledby="t-fluxo">
<div class="topo"><h2 id="t-fluxo" class="rotulo">Próximos passos</h2>
<div class="legenda"><span><i class="bola agora"></i>agora</span><span><i class="bola voce"></i>depende de você</span><span><i class="bola"></i>depois</span></div></div>
<div class="trilho"><ol class="passos" style="grid-template-columns:repeat({n},minmax(160px,1fr));min-width:{n * 170}px">{''.join(itens)}</ol></div>
</section>"""


ESTILO = """
:root {
  --fundo: #eef1f5; --superficie: #ffffff; --superficie-alt: #f3f5f8; --borda: #dfe4eb;
  --texto: #1b2230; --texto-fraco: #5d6878; --marca: #1b2433;
  --acao: #2f6ea5; --acao-fraca: #e6eff8;
  --sucesso: #1d7f4b; --sucesso-fraca: #e3f3ea;
  --acento: #b47900; --acento-fraca: #fcefd9;
  --erro: #bf3a2c; --erro-fraca: #fbe9e6;
  --fonte-corpo: "DM Sans", ui-sans-serif, system-ui, "Segoe UI", Roboto, sans-serif;
  --fonte-titulo: "Space Grotesk", ui-sans-serif, system-ui, "Segoe UI", sans-serif;
  --fonte-numero: "DM Mono", ui-monospace, SFMono-Regular, Menlo, monospace;
}
@media (prefers-color-scheme: dark) { :root:not([data-theme="light"]) {
  --fundo: #0f1521; --superficie: #172031; --superficie-alt: #1d293d; --borda: #2c3a50;
  --texto: #e7edf5; --texto-fraco: #a2b0c3; --marca: #e7edf5;
  --acao: #8ebce8; --acao-fraca: #1d334f; --sucesso: #4dc287; --sucesso-fraca: #173a2a;
  --acento: #efa600; --acento-fraca: #3a2c10; --erro: #ef8a7e; --erro-fraca: #3d1e1b; color-scheme: dark } }
:root[data-theme="dark"] {
  --fundo: #0f1521; --superficie: #172031; --superficie-alt: #1d293d; --borda: #2c3a50;
  --texto: #e7edf5; --texto-fraco: #a2b0c3; --marca: #e7edf5;
  --acao: #8ebce8; --acao-fraca: #1d334f; --sucesso: #4dc287; --sucesso-fraca: #173a2a;
  --acento: #efa600; --acento-fraca: #3a2c10; --erro: #ef8a7e; --erro-fraca: #3d1e1b; color-scheme: dark }
* { box-sizing: border-box }
body { background: var(--fundo); color: var(--texto); font: 400 14px/1.5 var(--fonte-corpo);
  padding-block: 28px 48px; padding-left: max(16px, env(safe-area-inset-left, 0px)); padding-right: max(16px, env(safe-area-inset-right, 0px)) }
.pagina { max-width: 1320px; margin: 0 auto; display: grid; gap: 26px }
header { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: end; gap: 12px 24px }
h1 { font: 600 1.75rem/1.15 var(--fonte-titulo); margin: 0; color: var(--marca); text-wrap: balance }
.sub { color: var(--texto-fraco); margin: 4px 0 0; max-width: 66ch }
.data { font: 500 0.8125rem var(--fonte-numero); color: var(--texto-fraco) }
.rotulo { font: 600 0.6875rem var(--fonte-corpo); letter-spacing: .06em; text-transform: uppercase; color: var(--texto-fraco); margin: 0 }
.contagem { display: flex; flex-wrap: wrap; gap: 8px 22px }
.contagem div { display: flex; align-items: baseline; gap: 6px }
.contagem b { font: 600 1.25rem var(--fonte-titulo); font-variant-numeric: tabular-nums }
.contagem .destaque b { color: var(--acento) }
.fluxo { background: var(--superficie); border: 1px solid var(--borda); border-radius: 10px; padding: 18px; display: grid; gap: 14px }
.trilho { overflow-x: auto; padding-bottom: 4px }
.passos { display: grid; list-style: none; margin: 0; padding: 0 }
.passos li { position: relative; padding: 22px 14px 0 0 }
.passos li::before { content: ""; position: absolute; top: 6px; left: 0; right: 0; height: 2px; background: var(--borda) }
.passos li::after { content: ""; position: absolute; top: 0; left: 0; width: 14px; height: 14px; border-radius: 50%; background: var(--superficie); border: 2px solid var(--texto-fraco) }
.passos li.agora::after { background: var(--acao); border-color: var(--acao) }
.passos li.voce::after { border-color: var(--acento); background: var(--acento-fraca) }
.passos .quando { font: 500 0.75rem var(--fonte-numero); color: var(--texto-fraco) }
.passos .oque { font-weight: 600; margin-top: 2px }
.passos .det { color: var(--texto-fraco); font-size: 0.8125rem; margin-top: 2px }
.legenda { display: flex; flex-wrap: wrap; gap: 6px 16px; color: var(--texto-fraco); font-size: 0.8125rem }
.legenda span { display: inline-flex; align-items: center; gap: 6px }
.bola { width: 11px; height: 11px; border-radius: 50%; border: 2px solid var(--texto-fraco); background: var(--superficie); display: inline-block }
.bola.agora { background: var(--acao); border-color: var(--acao) }
.bola.voce { background: var(--acento-fraca); border-color: var(--acento) }
.topo { display: flex; justify-content: space-between; gap: 8px; align-items: center; flex-wrap: wrap }
.quadro { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 14px; align-items: start }
@media (max-width: 1100px) { .quadro { grid-template-columns: repeat(2, minmax(0, 1fr)) } }
@media (max-width: 620px) { .quadro { grid-template-columns: minmax(0, 1fr) } }
.coluna { display: grid; gap: 10px; min-width: 0 }
.coluna > h2 { display: flex; justify-content: space-between; align-items: baseline; margin: 0; padding: 0 2px 6px; border-bottom: 2px solid var(--cor-col); font: 600 0.9375rem var(--fonte-titulo) }
.coluna > h2 .n { font: 500 0.8125rem var(--fonte-numero); color: var(--texto-fraco) }
.col-voce { --cor-col: var(--acento) } .col-andamento { --cor-col: var(--acao) }
.col-fazer { --cor-col: var(--texto-fraco) } .col-entregue { --cor-col: var(--sucesso) }
.col-voce .cartao { border-color: color-mix(in srgb, var(--acento) 45%, var(--borda)) }
.cartao { background: var(--superficie); border: 1px solid var(--borda); border-radius: 8px; padding: 12px; display: grid; gap: 6px; min-width: 0 }
.cartao h3 { margin: 0; font: 600 0.875rem/1.3 var(--fonte-corpo) }
.cartao p, .vazio { margin: 0; color: var(--texto-fraco); font-size: 0.8125rem }
.cartao ul { margin: 0; padding-left: 16px; color: var(--texto-fraco); font-size: 0.8125rem; display: grid; gap: 2px }
.cartao code { font: 0.75rem var(--fonte-numero); background: var(--superficie-alt); padding: 0 3px; border-radius: 3px; overflow-wrap: anywhere }
.cartao a { color: var(--acao) }
.id { font: 500 0.75rem var(--fonte-numero); color: var(--texto-fraco) }
.selo { font: 600 0.6875rem var(--fonte-corpo); letter-spacing: .03em; padding: 2px 7px; border-radius: 999px; white-space: nowrap }
.s-voce { background: var(--acento-fraca); color: var(--acento) } .s-acao { background: var(--acao-fraca); color: var(--acao) }
.s-ok { background: var(--sucesso-fraca); color: var(--sucesso) } .s-trava { background: var(--erro-fraca); color: var(--erro) }
.s-neutro { background: var(--superficie-alt); color: var(--texto-fraco) }
.commits { list-style: none; padding: 0 !important; gap: 4px !important }
.commits li { display: grid; grid-template-columns: auto 1fr; gap: 0 8px }
.commits .h { font: 500 0.75rem var(--fonte-numero); color: var(--texto-fraco); font-variant-numeric: tabular-nums }
footer { color: var(--texto-fraco); font-size: 0.8125rem; max-width: 80ch }
/* Blocos recolhíveis: o título de cada bloco (faixa, coluna e cartão) abre e fecha o conteúdo. */
.alternar { all: unset; cursor: pointer; display: inline-flex; align-items: center; gap: 6px; border-radius: 4px; min-width: 0 }
.alternar:focus-visible { outline: 2px solid var(--acao); outline-offset: 2px }
.alternar svg { flex: none; transition: transform .15s ease; color: var(--texto-fraco) }
.recolhido > .cabeca .alternar svg, .recolhido > h2 .alternar svg, .recolhido > .topo .alternar svg { transform: rotate(-90deg) }
.coluna.recolhido > :not(h2) { display: none }
.cartao.recolhido > :not(.cabeca) { display: none }
.fluxo.recolhido .trilho, .fluxo.recolhido .legenda { display: none }
.cabeca { display: grid; gap: 6px }
.comandos { display: flex; gap: 8px; margin-left: auto }
.comandos button { font: 500 0.75rem var(--fonte-corpo); color: var(--acao); background: var(--superficie); border: 1px solid var(--borda); border-radius: 6px; padding: 4px 10px; cursor: pointer }
.comandos button:focus-visible { outline: 2px solid var(--acao); outline-offset: 2px }
@media (prefers-reduced-motion: reduce) { .alternar svg { transition: none } }
"""

SCRIPT = """<script>
(() => {
  const CHAVE = '__CHAVE__';
  const seta = '<svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true"><path d="M3 4.5l3 3 3-3" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg>';
  let guardado = {};
  try { guardado = JSON.parse(localStorage.getItem(CHAVE) || '{}') } catch (e) {}
  const guardar = () => { try { localStorage.setItem(CHAVE, JSON.stringify(guardado)) } catch (e) {} };
  const blocos = [];
  const preparar = (bloco, titulo, chave) => {
    if (!titulo) return;
    const botao = document.createElement('button');
    botao.type = 'button'; botao.className = 'alternar';
    botao.innerHTML = seta;
    const ehColuna = titulo.tagName === 'H2' && bloco.classList.contains('coluna');
    while (titulo.firstChild && !(ehColuna && titulo.firstChild.nodeType === 1 && titulo.firstChild.tagName === 'SPAN')) botao.appendChild(titulo.firstChild);
    titulo.insertBefore(botao, titulo.firstChild);
    const aplicar = (fechado) => { bloco.classList.toggle('recolhido', fechado); botao.setAttribute('aria-expanded', String(!fechado)) };
    aplicar(!!guardado[chave]);
    botao.addEventListener('click', () => { const f = !bloco.classList.contains('recolhido'); aplicar(f); guardado[chave] = f; guardar() });
    blocos.push({ chave, aplicar });
  };
  const fluxo = document.querySelector('.fluxo');
  if (fluxo) preparar(fluxo, fluxo.querySelector('h2'), 'fluxo');
  document.querySelectorAll('.coluna').forEach((col, i) => {
    const h2 = col.querySelector(':scope > h2');
    const nome = (col.className.match(/col-[a-z]+/) || ['col-' + i])[0];
    preparar(col, h2, nome);
    col.querySelectorAll(':scope > .cartao').forEach((c, j) => {
      const h3 = c.querySelector(':scope > h3');
      const cabeca = document.createElement('div'); cabeca.className = 'cabeca';
      const primeiro = c.firstElementChild;
      if (primeiro && primeiro.classList.contains('topo')) cabeca.appendChild(primeiro);
      if (h3) cabeca.appendChild(h3);
      c.insertBefore(cabeca, c.firstChild);
      preparar(c, h3, 'cartao-' + nome + '-' + (h3 ? h3.textContent.trim() : j));
    });
  });
  document.querySelectorAll('[data-tudo]').forEach(b => b.addEventListener('click', () => {
    const f = b.dataset.tudo === 'fechar';
    blocos.forEach(x => { x.aplicar(f); guardado[x.chave] = f }); guardar();
  }));
})();
</script>
"""


def gerar_html(texto: str) -> str:
    titulo, abertura, mapa = secoes(texto)
    titulo = titulo or "Quadro do projeto"
    sub = " ".join(x.strip() for x in abertura if x.strip() and not x.strip().startswith("<!--"))
    colunas, contagem = [], []
    for nome, classe, selo in COLUNAS:
        lista = cartoes(mapa.get(nome, []))
        corpo = "".join(cartao_html(c, selo) for c in lista)
        n = len(lista)
        if nome == "Entregue":
            commits = commits_do_bloco(mapa.get(nome, []))
            if commits:
                linhas = []
                for c in commits:
                    partes = [p.strip() for p in c.split("·", 2)]
                    if len(partes) == 3:
                        linhas.append(f'<li><span class="h">{inline(partes[0][5:] if len(partes[0]) == 10 else partes[0])}</span><span>{inline(partes[2])}</span></li>')
                corpo = (f'<div class="cartao"><h3>Últimos commits</h3>'
                         f'<ul class="commits">{"".join(linhas)}</ul></div>') + corpo
        if not corpo:
            corpo = '<p class="vazio">Nada aqui agora.</p>'
        colunas.append(f'<section class="coluna col-{classe}"><h2>{nome} <span class="n">{n}</span></h2>{corpo}</section>')
        destaque = ' class="destaque"' if classe == "voce" and n else ""
        contagem.append(f'<div{destaque}><b>{n}</b><span class="rotulo">{nome.lower()}</span></div>')
    agora = datetime.now().strftime("%d/%m/%Y %H:%M")
    return f"""<title>{html.escape(titulo)}</title>
<meta name="claude:viewport-fit-sides" content="cover">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=DM+Mono:wght@400;500&family=DM+Sans:wght@400;500;600&family=Space+Grotesk:wght@500;600&display=swap">
<style>{ESTILO}</style>
<div class="pagina">
<header><div><h1>{inline(titulo)}</h1>{f'<p class="sub">{inline(sub)}</p>' if sub else ''}</div>
<div class="data">atualizado em {agora}</div></header>
<div class="contagem"><div class="comandos"><button type="button" data-tudo="abrir">Expandir tudo</button><button type="button" data-tudo="fechar">Recolher tudo</button></div>{''.join(contagem)}</div>
{passos_html(mapa.get('Próximos passos', []))}
<main class="quadro">{''.join(colunas)}</main>
<footer>Gerado do <code>ESTADO.md</code> do projeto pela skill quadro. Cada commit entra sozinho na lista de entregues; a troca de coluna dos cartões é feita pelo agente ao fim de cada tarefa.</footer>
</div>
""" + SCRIPT.replace("__CHAVE__", "quadro-" + re.sub(r"[^a-z0-9]+", "-", titulo.lower()).strip("-") + "-recolhidos")


def cmd_html(base: Path) -> Path | None:
    estado = base / ESTADO
    if not estado.exists():
        return None
    saida = base / SAIDA
    saida.parent.mkdir(exist_ok=True)
    saida.write_text(gerar_html(estado.read_text(encoding="utf-8")), encoding="utf-8")
    return saida


# ---------------------------------------------------------------- ganchos

def operacao_em_curso() -> bool:
    for nome in ("rebase-merge", "rebase-apply", "MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD", "BISECT_LOG"):
        caminho = git("rev-parse", "--git-path", nome)
        if caminho and Path(caminho).exists():
            return True
    return False


def registrar_commit(texto: str, entrada: str, assunto: str) -> str:
    linhas = texto.splitlines()
    try:
        i, j = linhas.index(INICIO), linhas.index(FIM)
    except ValueError:
        # cria o bloco no fim da seção Entregue (ou do arquivo)
        pos = len(linhas)
        dentro = False
        for k, linha in enumerate(linhas):
            if linha.strip() == "## Entregue":
                dentro, pos = True, len(linhas)
            elif dentro and linha.startswith("## "):
                pos = k
                break
        if not any(linha.strip() == "## Entregue" for linha in linhas):
            linhas += ["", "## Entregue"]
            pos = len(linhas)
        linhas[pos:pos] = ["", INICIO, FIM, ""]
        i, j = linhas.index(INICIO), linhas.index(FIM)
    atuais = [x for x in linhas[i + 1:j] if x.startswith("- ")]
    hoje = entrada[2:12]
    # commit refeito (amend): mesmo assunto e mesmo dia substitui a entrada anterior
    atuais = [x for x in atuais if not (x[2:12] == hoje and x.split("·", 2)[-1].strip() == assunto)]
    novas = [entrada] + atuais
    linhas[i + 1:j] = novas[:MAX_COMMITS]
    return "\n".join(linhas) + "\n"


def cmd_commit() -> int:
    base = raiz()
    estado = base / ESTADO
    if not estado.exists() or operacao_em_curso():
        return 0
    arquivos = set(git("diff-tree", "--no-commit-id", "--name-only", "-r", "--root", "HEAD").split())
    if arquivos and not arquivos <= {ESTADO}:
        dados = git("log", "-1", "--format=%ad%x1f%h%x1f%s", "--date=short").split("\x1f")
        if len(dados) == 3:
            data, h, assunto = dados
            assunto = assunto.replace("·", "-")
            texto = estado.read_text(encoding="utf-8")
            novo = registrar_commit(texto, f"- {data} · {h} · {assunto}", assunto)
            if novo != texto:
                estado.write_text(novo, encoding="utf-8")
    cmd_html(base)
    return 0


def resumo(cartao: dict) -> str:
    texto = " ".join(x.strip().lstrip("- ") for x in cartao["corpo"] if x.strip() and not x.strip().startswith("<!--"))
    primeira = re.split(r"(?<=[.!?])\s", texto, maxsplit=1)[0] if texto else ""
    selo = f" [{cartao['selo']}]" if cartao["selo"] else ""
    return f"- {cartao['titulo']}{selo}" + (f": {primeira}" if primeira else "")


def cmd_sessao() -> int:
    base = raiz()
    estado = base / ESTADO
    if not estado.exists():
        return 0
    texto = estado.read_text(encoding="utf-8")
    _, _, mapa = secoes(texto)
    linhas = ["Quadro do projeto (ESTADO.md; o usuário acompanha pelo artefato"
              + (f" {url_do_artefato(texto)}" if url_do_artefato(texto) else "") + "):"]
    for nome in ("Depende de você", "Em andamento"):
        lista = cartoes(mapa.get(nome, []))
        linhas.append(f"{nome} ({len(lista)}):")
        linhas += [resumo(c) for c in lista] or ["- nada"]
    if len(linhas) > MAX_LINHAS_SESSAO:
        linhas = linhas[:MAX_LINHAS_SESSAO - 1] + ["- (mais itens no ESTADO.md)"]
    linhas.append("Ao fim de cada tarefa, mova no ESTADO.md os cartões que mudaram de coluna e republique o quadro (skill quadro).")
    print(json.dumps({"hookSpecificOutput": {"hookEventName": "SessionStart",
                                             "additionalContext": "\n".join(linhas)}}, ensure_ascii=False))
    return 0


def cmd_lembrete() -> int:
    try:
        evento = json.load(sys.stdin)
    except Exception:
        return 0
    comando = str((evento.get("tool_input") or {}).get("command", ""))
    if not re.search(r"\bgit\b(?:\s+-\S+(?:\s+\S+)?)*\s+commit\b", comando):
        return 0
    base = Path(evento.get("cwd") or ".")
    # um `cd <pasta>` ou `git -C <pasta>` antes do commit muda o repositório
    antes = comando[:re.search(r"\bcommit\b", comando).start()]
    pastas = re.findall(r"(?:\bcd|\bgit\s+-C)\s+(\"[^\"]+\"|'[^']+'|\S+)", antes)
    if pastas:
        alvo = pastas[-1].strip("\"'").replace("$HOME", str(Path.home()))
        alvo = Path(alvo).expanduser()
        base = alvo if alvo.is_absolute() else base / alvo
    topo = git("rev-parse", "--show-toplevel", cwd=base) if base.is_dir() else ""
    if not topo:
        return 0
    estado = Path(topo or base) / ESTADO
    if not estado.exists():
        return 0
    url = url_do_artefato(estado.read_text(encoding="utf-8"))
    msg = ("Commit feito num projeto com quadro: o gancho do git já pôs o commit em «Entregue» no ESTADO.md "
           "e regerou .quadro/quadro.html. Antes de encerrar a tarefa, mova os cartões que mudaram de coluna, "
           "rode a skill quadro (`quadro.py html`) e republique o artefato"
           + (f" {url}" if url else "") + ". O ESTADO.md alterado vai junto com o próximo commit.")
    print(json.dumps({"hookSpecificOutput": {"hookEventName": "PostToolUse", "additionalContext": msg}},
                     ensure_ascii=False))
    return 0


GANCHO_GIT = """#!/bin/sh
# quadro: registra o commit no ESTADO.md e regera o painel (skill quadro, global)
s="$HOME/.claude/skills/quadro/scripts/quadro.py"
[ -f "$s" ] && "$HOME/.claude/bin/py" "$s" commit >/dev/null 2>&1
exit 0
"""


def comando_claude(sub: str) -> str:
    return (f's="$HOME/.claude/skills/quadro/scripts/quadro.py"; '
            f'[ -f "$s" ] && "$HOME/.claude/bin/py" "$s" {sub} || true')


def hooks_do_repositorio(base: Path) -> Path:
    """O `.git/hooks` de verdade; `--git-path hooks` cederia ao core.hooksPath."""
    comum = Path(git("rev-parse", "--git-common-dir", cwd=base) or ".git")
    return (comum if comum.is_absolute() else base / comum) / "hooks"


def pasta_de_ganchos(base: Path) -> tuple[Path, list[str], list[str]]:
    """Escolhe onde gravar o post-commit: de preferência `.githooks/`, versionada, para o gancho
    acompanhar o projeto em qualquer cópia. Devolve (pasta, feitos, avisos)."""
    versionada = base / ".githooks"

    def caminho(valor: str) -> Path:
        p = Path(valor).expanduser()  # o hooksPath global costuma vir como «~/...»
        return p if p.is_absolute() else base / p

    local = git("config", "--local", "core.hooksPath", cwd=base)
    if local:
        pasta = caminho(local)
        if pasta.resolve().is_relative_to(base.resolve()):
            return pasta, [], []
        return versionada, [], [f"o core.hooksPath deste repositório aponta para fora dele ({local}); "
                                "o gancho em .githooks/ só roda se esse diretório o chamar"]
    global_ = git("config", "--global", "core.hooksPath", cwd=base)
    if global_:
        despachante = caminho(global_) / "post-commit"
        texto = despachante.read_text(errors="ignore") if despachante.exists() else ""
        if ".githooks" in texto:
            return versionada, [], []
        return versionada, [], [f"o core.hooksPath global ({global_}) não chama .githooks/; "
                                "o gancho do quadro não roda até o despachante global passar a chamá-la"]
    padrao = hooks_do_repositorio(base)
    existentes = [p for p in padrao.glob("*") if p.is_file() and not p.name.endswith(".sample")] if padrao.exists() else []
    if existentes:
        # apontar o hooksPath para .githooks/ desligaria os ganchos que já existem
        return padrao, [], ["o repositório já tem ganchos em .git/hooks; o do quadro foi para lá e não é versionado"]
    git("config", "core.hooksPath", ".githooks", cwd=base)
    return versionada, ["core.hooksPath = .githooks (vale só nesta cópia: em outra, rode «instalar» de novo)"], []


def cmd_instalar() -> int:
    base = raiz()
    # 1. gancho post-commit
    pasta, feitos, avisos = pasta_de_ganchos(base)
    pasta.mkdir(parents=True, exist_ok=True)
    gancho = pasta / "post-commit"
    if gancho.exists() and MARCA not in gancho.read_text():
        gancho.write_text(gancho.read_text().rstrip("\n") + "\n\n" + GANCHO_GIT.split("\n", 1)[1])
    elif not gancho.exists():
        gancho.write_text(GANCHO_GIT)
    gancho.chmod(0o755)
    feitos.append(f"gancho {gancho.relative_to(base) if gancho.is_relative_to(base) else gancho}")
    # gancho antigo, de instalação anterior em .git/hooks: rodaria em dobro
    antigo = hooks_do_repositorio(base) / "post-commit"
    if antigo.exists() and antigo.resolve() != gancho.resolve():
        if antigo.read_text() == GANCHO_GIT:
            antigo.unlink()
            feitos.append("removido o gancho antigo de .git/hooks")
        elif MARCA in antigo.read_text():
            avisos.append(f"{antigo} também chama o quadro; retire de lá a parte do quadro")
    # 2. ganchos do Claude Code no projeto
    cfg = base / ".claude" / "settings.json"
    cfg.parent.mkdir(exist_ok=True)
    dados = json.loads(cfg.read_text()) if cfg.exists() else {}
    hooks = dados.setdefault("hooks", {})
    for evento, matcher, sub in (("SessionStart", "startup|resume|clear|compact", "sessao"),
                                 ("PostToolUse", "Bash", "lembrete")):
        lista = hooks.setdefault(evento, [])
        if not any(MARCA in h.get("command", "") for g in lista for h in g.get("hooks", [])):
            lista.append({"matcher": matcher, "hooks": [{"type": "command", "command": comando_claude(sub), "timeout": 10}]})
    cfg.write_text(json.dumps(dados, ensure_ascii=False, indent=2) + "\n")
    feitos.append(".claude/settings.json (SessionStart e PostToolUse)")
    # 3. o HTML gerado fica fora do git
    ign = base / ".gitignore"
    atual = ign.read_text() if ign.exists() else ""
    if ".quadro/" not in atual.splitlines():
        ign.write_text(atual.rstrip("\n") + ("\n" if atual else "") + "\n# painel gerado pela skill quadro\n.quadro/\n")
        feitos.append(".gitignore (.quadro/)")
    print("instalado: " + "; ".join(feitos))
    for aviso in avisos:
        print("aviso: " + aviso)
    return 0


def main() -> int:
    sub = sys.argv[1] if len(sys.argv) > 1 else "html"
    if sub == "html":
        saida = cmd_html(raiz())
        print(saida if saida else f"sem {ESTADO} na raiz do projeto")
        return 0 if saida else 1
    return {"commit": cmd_commit, "sessao": cmd_sessao, "lembrete": cmd_lembrete,
            "instalar": cmd_instalar}.get(sub, lambda: (print(__doc__), 2)[1])()


if __name__ == "__main__":
    sys.exit(main())
