# Cargo audit — atualização do rusqlite

Data: 2026-12-30

## Diagnóstico

O workflow **Dependency security** ficou vermelho no job Cargo audit
(run 52834542139, commit `c15522c`) depois que `src-tauri/Cargo.lock`
passou a ser versionado na PV-034. O cruzamento do lockfile com a base
RustSec apontou uma única vulnerabilidade não retirada:
**RUSTSEC-2026-0459** (CVE-2026-119375) em `libsqlite3-sys 0.35.0`,
trazido por `rusqlite 0.37.0`. Versões do SQLite anteriores à 3.54.0
podem devolver memória não inicializada do cache de páginas ao abrir um
banco acompanhado de um `-wal` com tamanho de página diferente; a
correção entrou em `libsqlite3-sys >= 0.39.0`, lançado com o
`rusqlite 0.41`.

## Correção

- `rusqlite` atualizado de `0.37` para `0.41` no `Cargo.toml`
  (versão mínima corrigida, sem salto maior de API).
- `Cargo.lock` regenerado: `rusqlite 0.41.1`,
  `libsqlite3-sys 0.39.1` (SQLite 3.54.1 embutido), `hashlink 0.12.3`.

## Validação

- Cruzamento do novo lockfile com a base RustSec: nenhuma
  vulnerabilidade não retirada restante. O binário `cargo-audit` não
  compilou neste ambiente (falha no `aws-lc-sys`); a confirmação final
  é o job Cargo audit do GitHub Actions neste commit.
- Suíte Rust isolada (domínio, aplicação e infraestrutura, sem a
  camada Tauri): 33 testes unitários + 5 de backend (PV-031) + 1 de
  aceitação (PV-033) verdes com o rusqlite novo; Clippy sem avisos no
  código do projeto.
- `cargo fmt --check`, `npm run check` (typecheck, lint, formatação e
  11 testes Vitest) e `npm run build` verdes.
- Não validado aqui: janela desktop e instalador no Windows.
