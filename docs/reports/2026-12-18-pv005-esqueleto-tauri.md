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

- A janela desktop foi **validada por João no Windows** em 18/12/2026: após extrair os ícones padrão do template para `src-tauri/icons/` (o build do Windows exige `icons/icon.ico` já em desenvolvimento), `npm run tauri dev` compilou e a janela nativa do PhotoVault abriu carregando o frontend. João confirmou: "tudo correto".
- Os ícones em uso são os padrão do template; gerar os ícones definitivos a partir da identidade visual antes do instalador (PV-035), por exemplo com `npm run tauri icon`.
- A organização de diretórios do frontend e a validação completa de build continuam sendo a entrega da PV-006.

## Estado do projeto

- Fase de documentação encerrada (PV-001 a PV-004 fechadas).
- Esqueleto Tauri 2 + React/TypeScript presente na raiz e validado no Windows; PV-005 concluída e fechada.

## Próximos passos

1. PV-006: organizar diretórios do frontend e validar build.
2. PV-007: estrutura modular em camadas.
