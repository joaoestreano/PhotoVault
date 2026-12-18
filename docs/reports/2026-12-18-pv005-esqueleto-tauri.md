# Relatório de atualização — 18/12/2026

## Escopo

PV-005 — Inicializar projeto Tauri 2, com as decisões confirmadas por João: identifier `com.joaoestreano.photovault`, npm e template React + TypeScript.

## O que foi feito

- Esqueleto gerado com `create-tauri-app` (Tauri 2, template React + TypeScript, npm) em pasta temporária e mesclado na raiz do repositório, sem sobrescrever `docs/`, README e LICENSE existentes.
- Nomes ajustados do nome temporário do scaffold para o projeto: pacote `photovault`, crate `photovault`/`photovault_lib`, `productName` e título da janela `PhotoVault`, identifier `com.joaoestreano.photovault`.
- Estrutura criada: `src/` (frontend React), `src-tauri/` (Rust: `src/main.rs`, `src/lib.rs`, `tauri.conf.json`, `capabilities/`), `package.json`/`package-lock.json`, `vite.config.ts`, `index.html`, `tsconfig*.json`, `public/`.
- `.gitignore` mesclado: regras do template (Node, Rust/Tauri) combinadas com as regras já previstas no repositório (bancos locais, mídia privada, `.env`, editor/SO, logs).
- Dependências do frontend instaladas e build do frontend validado (`npm run build`: TypeScript + Vite, sem erros).

## Validação e pendências

- A janela desktop ainda **não** foi validada: o ambiente de geração não tinha Rust nem Windows. Para concluir o checklist da PV-005, rodar no Windows (Rust MSVC + C++ Build Tools + WebView2 + Node LTS):

```powershell
npm install
npm run tauri dev
```

- Critério de pronto: a janela nativa do PhotoVault abre carregando o frontend. A primeira compilação do Rust demora alguns minutos.
- Os ícones padrão do template não foram incluídos neste commit; gerar os ícones do app a partir da identidade visual definitiva antes do instalador (PV-035), por exemplo com `npm run tauri icon`.
- A organização de diretórios do frontend e a validação completa de build continuam sendo a entrega da PV-006.

## Estado do projeto

- Fase de documentação encerrada (PV-001 a PV-004 fechadas).
- Esqueleto Tauri 2 + React/TypeScript presente na raiz, aguardando validação da janela desktop no Windows para fechar a PV-005.

## Próximos passos

1. Validar `npm run tauri dev` no Windows e fechar a PV-005 com o checklist marcado.
2. PV-006: organizar diretórios do frontend e validar build.
3. PV-007: estrutura modular em camadas.
