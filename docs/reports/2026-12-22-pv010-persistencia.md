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

## Correção do CI (Clippy)

- A execução do CI do commit `49248a3`
  (https://github.com/joaoestreano/PhotoVault/actions/runs/51159972202)
  ficou vermelha no passo **Run Clippy** (`-D warnings`): frontend e
  formatação passaram, mas os testes Rust nem rodaram no CI. Causa: os
  módulos `domain` e `infrastructure` eram privados em `lib.rs`, então
  entidades, traits e repositórios da PV-010 — ainda só exercitados nos
  testes, até os comandos da PV-011 consumi-los — eram apontados como
  `dead_code`.
- Correção, sem mudança de comportamento: `domain` e `infrastructure`
  passaram a módulos públicos da biblioteca em `src-tauri/src/lib.rs`,
  com comentário registrando o motivo. Reproduzido localmente com o mesmo
  código de domínio/infraestrutura: antes, 28 erros de `dead_code`;
  depois, `cargo clippy --all-targets --all-features -- -D warnings`
  limpo e os 6 testes de persistência verdes. O CI da correção confirma
  fmt + Clippy + testes na main.

## Pendências

- Nenhuma decisão nova foi inventada. Próxima frente na ordem do backlog:
  PV-011 (interface base), usando os comandos Tauri sobre estes
  repositórios.
