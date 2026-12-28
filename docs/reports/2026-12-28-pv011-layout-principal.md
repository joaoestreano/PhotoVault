# PV-011 — Layout principal

Data: 2026-12-28
Issue: #11 (PV-011 — Desenvolver layout principal)

## O que foi feito

- Estrutura da aplicação em shell com barra lateral fixa e área de
  conteúdo (`src/app/App.tsx`).
- Barra lateral (`src/app/Sidebar.tsx`) com marca do PhotoVault e os
  itens de navegação: Biblioteca, Álbuns, Favoritos, Duplicados e
  Configurações.
- Navegação por estado entre as cinco seções, com item ativo destacado
  e `aria-current` na seção atual; definições das seções em
  `src/app/sections.ts`.
- Área de conteúdo com cabeçalho (título e descrição da seção) e estado
  vazio próprio de cada seção.
- Identidade visual definida em tokens CSS (`src/styles/app.css`):
  tema escuro azul-petróleo com acento ciano, escolhido por João em
  23/12/2026. Layout responsivo: abaixo de 760px a barra lateral vira
  uma faixa de ícones.

Fora do escopo desta issue, como planejado: componentes reutilizáveis
(PV-012) e grade da galeria (PV-013).

## Validação

Checklist da issue, item a item:

- [x] Criar estrutura da aplicação — shell em grade barra lateral +
      conteúdo.
- [x] Implementar barra lateral — marca, navegação e rodapé.
- [x] Implementar área de conteúdo — cabeçalho e corpo por seção.
- [x] Criar navegação — cinco seções alternáveis por estado.
- [x] Definir identidade visual — tokens azul-petróleo/ciano.

Verificações executadas localmente: `npm run typecheck`,
`npm run lint` e `npm run build` sem erros. O `npm run check`
completo aponta formatação em 21 arquivos de documentação
pré-existentes, fora desta entrega e fora do CI; os arquivos desta
issue estão formatados com Prettier.

Não validado neste ambiente: a janela desktop no Windows de João
(`npm run tauri dev`), pois aqui não há as bibliotecas gráficas do
Tauri (gdk-3.0). O CI do commit é a validação de frontend e Rust.
