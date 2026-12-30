# PV-033 — Testes de integração e aceitação

Data: 2026-12-30

## Entrega

- Novo `src-tauri/tests/acceptance.rs`: fluxo completo sobre banco SQLite em arquivo real.
- Importação: arquivo avulso catalogado, reimportação sem duplicar.
- Indexação: pasta recursiva entra sem duplicar o já importado (foto, cópia idêntica e vídeo = 3 registros).
- Persistência: fechar e reabrir o banco mantém catálogo, álbum e favorito.
- Organização: álbum, tag e favorito sobre a mesma mídia.
- Visualização: busca com filtro encontra a mídia, miniatura JPEG é gerada no cache, duplicados por conteúdo agrupam as duas cópias, backup exporta e restaura sem perder registros e o original permanece intacto.

## Validação

- Teste de aceitação verde na suíte isolada; CI no Windows roda a suíte completa.
- Aceitação visual na janela (galeria, visualizador, player) já evidenciada pelos prints reais do João em 29/12; revalidar após as correções segue pendente no Windows dele.
