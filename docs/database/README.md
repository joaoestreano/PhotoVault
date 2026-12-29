# Banco de dados

## Tecnologia

SQLite local. Schema de referência em [`schema.sql`](schema.sql); a PV-010
implementa conexão, migrations versionadas e repositórios sobre este modelo.

## Objetivo

Persistir o catálogo e as configurações do PhotoVault. Os arquivos originais
permanecem nos locais controlados pelo usuário; o banco guarda referências e
metadados, nunca o conteúdo binário original.

## Decisões (2026-12-22)

- **Album é manual** (o usuário monta, via `album_media`) e **Collection é
  inteligente** (regra salva em `rule_json`, se monta sozinha; sem tabela de
  ligação).
- **Favorite é tabela própria** (`favorite`), guardando `favorited_at`.
- **Arquivo movido/apagado fora do app é marcado como ausente**
  (`media.missing_at`), sem apagar o registro: tags, álbuns e favorito são
  preservados e a limpeza é oferecida ao usuário, nunca silenciosa.

## Entidades

### Media — a foto/vídeo em si

| Campo          | Tipo                 | Nota                                      |
| -------------- | -------------------- | ----------------------------------------- |
| id             | INTEGER PK           |                                           |
| path           | TEXT UNIQUE NOT NULL | caminho absoluto do arquivo original      |
| file_name      | TEXT NOT NULL        |                                           |
| media_type     | TEXT NOT NULL        | `photo` ou `video` (CHECK)                |
| file_size      | INTEGER NOT NULL     | bytes                                     |
| width / height | INTEGER              | nulos se não lidos                        |
| duration_ms    | INTEGER              | só vídeo                                  |
| taken_at       | TEXT (ISO 8601 UTC)  | EXIF; nulo se ausente                     |
| imported_at    | TEXT NOT NULL        | ISO 8601 UTC                              |
| hash           | TEXT                 | detectar duplicado/movido; índice         |
| thumbnail_path | TEXT                 | cache gerado, fora do original            |
| missing_at     | TEXT                 | preenchido quando o arquivo some do disco |

### Album — agrupamento manual

`id`, `name` UNIQUE, `description`, `cover_media_id` → Media
(ON DELETE SET NULL), `created_at`, `updated_at`. Ligação N:N via
**album_media** (`album_id`, `media_id`, `added_at`, `position`; PK composta,
ON DELETE CASCADE dos dois lados).

### Tag + MediaTag

Tag: `id`, `name` UNIQUE (normalizado em minúsculas pela aplicação),
`created_at`. MediaTag: `media_id`, `tag_id`, PK composta,
ON DELETE CASCADE dos dois lados.

### Favorite — tabela própria

`media_id` PK → Media (ON DELETE CASCADE), `favorited_at`.

### Collection — agrupamento inteligente

`id`, `name` UNIQUE, `rule_json` NOT NULL (critério salvo, ex.:
`{"tag":"viagem"}`; a camada `application` valida o formato),
`created_at`, `updated_at`. Sem tabela de ligação: o conteúdo é derivado da
regra a cada consulta.

### Settings

`key` TEXT PK, `value` TEXT NOT NULL, `updated_at`. Chave-valor simples; a
camada `application` valida os tipos.

## Relacionamentos

```mermaid
erDiagram
    Media ||--o{ AlbumMedia : "está em"
    Album ||--o{ AlbumMedia : "contém"
    Media ||--o{ MediaTag : "tem"
    Tag ||--o{ MediaTag : "classifica"
    Media ||--o| Favorite : "pode ser"
    Album }o--o| Media : "capa"
    Collection ||--o{ Media : "regra seleciona"
```

## Diretrizes

- Migrations versionadas a partir deste schema (PV-010).
- Datas em TEXT ISO 8601, UTC.
- `PRAGMA foreign_keys = ON` e WAL são configuração da conexão (PV-010).
- Índices iniciais: `media(hash)`, `media(taken_at)`, `media(missing_at)`.
  Índices de busca adicionais e FTS entram se a busca pedir, em issue própria.
- Caminhos são referências que podem ficar indisponíveis (`missing_at`).
