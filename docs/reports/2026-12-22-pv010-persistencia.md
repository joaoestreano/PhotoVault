# PV-010 — Persistência local (2026-12-22)

## O que foi feito
- **Conexão SQLite** (`src-tauri/src/infrastructure/database.rs`): `Database::open`
  configura `PRAGMA foreign_keys = ON`, `journal_mode = WAL`,
  `synchronous = NORMAL` e `busy_timeout`, conforme o modelo da PV-009.
  Biblioteca: `rusqlite` 0.37 com SQLite embutido (`bundled`), sem depender
  de SQLite instalado no sistema.
- **Migrations versionadas** (`src-tauri/migrations/0001_initial.sql`):
  schema da PV-009 embutido no binário, aplicado em ordem, cada migration
  em sua transação e registrada em `schema_migrations`. Reabrir um banco já
  migrado é no-op.
- **Inicialização do banco** (`src-tauri/src/lib.rs`): no `setup` do Tauri,
  o banco é aberto/criado como `photovault.db` no diretório de dados do app
  (`app_data_dir`), migrado e registrado como estado. O frontend nunca
  acessa o banco diretamente.
- **Repositórios** (`src-tauri/src/infrastructure/repositories.rs`)
  implementando as interfaces do domínio (`src-tauri/src/domain/mod.rs`,
  entidades e traits sem tipos de SQLite): Media (inserir, buscar por id e
  por path, listar, marcar/limpar ausente sem apagar, apagar), Album
  (criar, listar, adicionar mídia com posição, listar mídias), Tag
  (criar-ou-obter com nome normalizado em minúsculas, marcar mídia, listar),
  Favorite em tabela própria (adicionar, remover, consultar, listar),
  Collection com regra salva (criar, listar) e Settings chave-valor
  (obter, salvar com upsert).
- Decisões de 2026-12-22 preservadas: Album manual × Collection inteligente,
  Favorite em tabela própria, arquivo ausente marcado com `missing_at`.

## Validação
- 6 testes de persistência (`cargo test`), todos verdes:
  migrations criam as 8 tabelas e são idempotentes; `foreign_keys`
  rejeita favorito de mídia inexistente; banco em arquivo usa WAL;
  mídia faz round-trip e marca/limpa ausente sem apagar o registro;
  álbum, tag, favorito, coleção e settings funcionam; apagar mídia cai
  em CASCADE nos vínculos.
- `cargo fmt` aplicado (rustfmt da PV-008).
- Neste ambiente, o build completo do app Tauri não roda por falta das
  bibliotecas gráficas do sistema (gdk-3.0); os testes de persistência
  foram executados com o mesmo código de domínio/infraestrutura e a
  compilação completa fica para o CI e para o `npm run tauri dev` local.

## Pendências
- Nenhuma decisão nova foi inventada. Próxima frente na ordem do backlog:
  PV-011 (interface base), usando os comandos Tauri sobre estes
  repositórios.
