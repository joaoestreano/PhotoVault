# PV-035 — Instalador Windows

Data: 2026-12-30

## Entrega

- Build de produção configurado: bundle NSIS por usuário (sem administrador), idioma Português (Brasil), publicador, descrição e categoria no `tauri.conf.json`; metadados do crate corrigidos.
- Ícone definitivo desenhado como fonte vetorial em `docs/assets/icon.svg` (cofre/lente ciano sobre azul-petróleo) com comando de regeneração documentado. Os binários em `src-tauri/icons/` ainda são os do template: a integração do GitHub não aceita push de binários por aqui, então a regeneração (`npm run tauri icon`) entra no Windows do João antes da release pública.
- Geração do instalador: `npm run tauri build` local ou workflow `release.yml` no GitHub Actions a partir de uma tag, publicando os artefatos.
- Procedimento completo em `docs/installer.md`, incluindo validação em ambiente limpo, atualização por cima preservando o catálogo e desinstalação sem tocar originais.

## Validação

- `npm run check` e `npm run build` verdes; CI do commit conferido.
- Não validado aqui (sem Windows neste ambiente): gerar o `.exe`, instalar, atualizar, desinstalar e ambiente limpo — checklist manual em `docs/installer.md` para o João.
