# PV-023 — Filtros e pesquisa

Data: 2026-12-29
Issue: #23 (PV-023 — Implementar filtros e pesquisa)

## O que foi feito

- `MediaFilter` no domínio e `search` no repositório SQLite, com
  cláusulas parametrizadas combinadas com AND: texto no nome/caminho
  (LIKE com escape, `%`/`_` literais, sem diferenciar maiúsculas),
  tipo de mídia, período por data de captura (ou importação sem
  EXIF), tag, câmera (fabricante/modelo), só favoritos e só ausentes.
- Comando `search_media` com validação de tipo e formato de data.
- Biblioteca ganha barra de filtros: pesquisa por nome, tipo, datas
  de/até, tag, câmera, favoritos e ausentes, com limpar filtros,
  busca com debounce de 250 ms e estado vazio próprio para "nenhum
  resultado" (diferente de catálogo vazio).

## Validação

Checklist da issue, item a item:

- [x] Pesquisar por nome.
- [x] Filtrar por tipo de mídia.
- [x] Filtrar por data.
- [x] Filtrar por tags.
- [x] Filtrar por metadados disponíveis.
- [x] Combinar filtros.

Teste novo de repositório combinando nome+tipo+período+tag+câmera+
favoritos, combinação sem resultado e `%` literal. Suíte isolada
verde com Clippy limpo. Frontend: typecheck, lint e build verdes.

Não validado aqui: janela desktop no Windows (`npm run tauri dev`).
