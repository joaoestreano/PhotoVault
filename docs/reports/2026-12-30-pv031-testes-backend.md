# PV-031 — Testes automatizados do backend

Data: 2026-12-30

## Entrega

- Novo arquivo `src-tauri/tests/backend.rs` com testes que cruzam as camadas, somando-se aos unitários existentes.
- Regras de domínio: agrupamento de duplicados por hash e nomes de tipo de mídia.
- Casos de uso: classificação por extensão e formatação ISO de instantes (`application` tornou-se público para os testes de integração).
- Repositórios: busca com filtro combinável, paginação, álbuns/tags em lote e favoritos.
- Operações de arquivos: importação com erro por arquivo, indexação sem duplicar e original intacto.
- Tratamento de erros: backup inválido recusado com catálogo preservado e mensagem de `PersistenceError`.

## Validação

- Suíte Rust isolada (sem Tauri) verde, incluindo os 5 novos testes de integração; Clippy `-D warnings` limpo no isolado.
- CI no Windows roda a suíte completa do crate, incluindo `tests/backend.rs`.
- Não validado aqui: janela desktop no Windows.
