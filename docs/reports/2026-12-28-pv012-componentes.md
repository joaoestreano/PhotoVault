# PV-012 — Componentes reutilizáveis

Data: 2026-12-28
Issue: #12 (PV-012 — Desenvolver componentes reutilizáveis)

## O que foi feito

Componentes em `src/components/`, exportados por `src/components/index.ts`
e estilizados em `src/styles/components.css` sobre os tokens
azul-petróleo/ciano da PV-011:

- Botão (`Button`): variantes primary, secondary, ghost e danger,
  estado de carregamento com spinner e `aria-busy`.
- Formulário (`TextField`): rótulo associado, dica, erro com
  `aria-invalid`/`aria-describedby` e foco visível.
- Modal (`Modal`): diálogo acessível (`role="dialog"`, `aria-modal`),
  fecha com Escape ou clique fora, foco inicial no botão de fechar.
- Carregamento (`Spinner`, `Skeleton`, `LoadingState`).
- Feedback (`EmptyState`, `Alert` e toasts via `ToastProvider`/
  `useToast`, com dispensa manual e automática).

Integração imediata: o estado vazio das seções usa `EmptyState`, o
botão "Sobre" usa `Button` e abre um `Modal`, e o `ToastProvider`
envolve a aplicação em `src/main.tsx`. Os demais componentes entram
em uso nas próximas issues (galeria, importação e configurações).

## Validação

Checklist da issue, item a item:

- [x] Criar componentes de botão.
- [x] Criar componentes de formulário.
- [x] Criar componentes de modal.
- [x] Criar componentes de carregamento.
- [x] Criar componentes de feedback.

`npm run typecheck`, `npm run lint` (sem warnings) e `npm run build`
sem erros localmente. Janela desktop no Windows (`npm run tauri dev`)
não validada neste ambiente; CI do commit é a validação registrada.
