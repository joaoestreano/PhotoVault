# PV-030 — Testes automatizados do frontend

Data: 2026-12-30

## Entrega

- Vitest + jsdom + Testing Library configurados (`vitest.config.ts`, `src/test/setup.ts`); script `npm test` e `npm run check` agora inclui os testes.
- Componentes: Button (clique/loading), EmptyState, Alert e TextField.
- Hook: `useDebouncedValue` extraído da galeria (debounce de 250 ms do filtro) e testado com timers falsos.
- Serviços: comandos Tauri mockados (importação, busca paginada, seletor nativo, autorização de mídia) e `errorMessage`.
- Fluxos principais: navegação lateral entre seções e formatação de tamanho na galeria.

## Validação

- `npm run check` verde: typecheck, lint, Prettier e 11 testes em 4 arquivos.
- `npm run build` verde.
- Não validado aqui: janela desktop no Windows (comando: `npm run tauri dev`).
