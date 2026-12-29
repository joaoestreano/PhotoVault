# Relatório — PV-009: modelo do banco SQLite (2026-12-22)

## O que foi feito

- Modelo SQLite fechado a partir do rascunho de 18/12/2026 e das 3 decisões
  de João em 22/12/2026:
  1. Album manual × Collection inteligente com regra salva;
  2. Favorite em tabela própria;
  3. arquivo movido/apagado marcado como ausente (`missing_at`), sem apagar
     o registro.
- `docs/database/README.md` reescrito: entidades Media, Album/AlbumMedia,
  Tag/MediaTag, Favorite, Collection e Settings, com campos, restrições e
  diagrama de relacionamentos (Mermaid ER).
- `docs/database/schema.sql` criado como schema de referência executável
  (8 tabelas, CHECKs, FKs com CASCADE/SET NULL e índices iniciais).
  Collection não tem tabela de ligação: o conteúdo deriva de `rule_json`.

## Validação

- Schema executado em SQLite real (3.45.1, banco em memória,
  `PRAGMA foreign_keys = ON`): as 8 tabelas criam sem erro.
- Inserções de exemplo em todas as tabelas; mídia ausente preservada com
  `missing_at` preenchido.
- CHECK de `media_type` rejeita valor fora de `photo`/`video`.
- Apagar uma Media: capa do Album vira NULL (SET NULL) e Favorite,
  AlbumMedia e MediaTag somem em CASCADE; `foreign_key_check` limpo.

## Fora do escopo / próximo passo

- PV-010: conexão, migrations versionadas e repositórios sobre este schema,
  incluindo `PRAGMA foreign_keys = ON` e WAL na conexão.
- Índices de busca adicionais/FTS só se a busca pedir, em issue própria.
