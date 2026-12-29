# ADR-0002: Estratégia local-first e privacidade

- Status: Accepted
- Data: 2026-12-02

## Contexto

O PhotoVault deve permitir organizar uma biblioteca multimídia sem depender de armazenamento em nuvem ou serviços externos.

## Decisão

Manter arquivos originais no local escolhido pelo usuário e armazenar localmente o catálogo, configurações, metadados e artefatos derivados necessários à aplicação.

## Consequências

- A aplicação deve funcionar sem conexão com a internet para suas funções centrais.
- A importação inicial será não destrutiva: catalogar não significa copiar, mover ou alterar o original.
- A localização e disponibilidade dos arquivos podem mudar; o catálogo deverá tratar arquivos ausentes.
- Backup do catálogo não deve ser confundido com backup dos arquivos originais.
