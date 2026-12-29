# ADR-0001: Stack desktop

- Status: Accepted
- Data: 2026-12-02

## Contexto

O projeto precisa de uma aplicação desktop com interface moderna, integração controlada com o sistema operacional e distribuição para Windows.

## Decisão

Adotar Tauri 2, Rust, React, TypeScript, Vite e SQLite.

## Consequências

- Tauri e Rust serão responsáveis pela fronteira com recursos locais.
- React/TypeScript será responsável pela interface.
- SQLite armazenará os dados do catálogo.
- Testes serão realizados no frontend e backend com ferramentas adequadas a cada camada.

## Observações

Versões exatas e dependências serão fixadas nos manifests e lockfiles quando o projeto for inicializado.
