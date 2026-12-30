# Instalador Windows (PV-035)

## Ícone definitivo

A fonte do ícone é `docs/assets/icon.svg` (cofre/lente ciano sobre
azul-petróleo, a identidade do app). Para regenerar todos os tamanhos
em `src-tauri/icons/` a partir de um PNG 1024×1024 exportado do SVG:

```bash
npm run tauri icon caminho/para/icon-1024.png
```

Os binários de ícone versionados hoje ainda são os padrão do template
Tauri; a regeneração acima os substitui antes da primeira release
pública.

## Build de produção e instalador

Pré-requisitos no Windows: Node.js LTS, Rust/Cargo, ferramentas C++ e
WebView2.

```bash
npm install
npm run check
npm run tauri build
```

O instalador NSIS (instalação por usuário, sem administrador) sai em
`src-tauri/target/release/bundle/nsis/`. O workflow
`.github/workflows/release.yml` faz o mesmo no GitHub Actions a partir
de uma tag existente e publica os artefatos na release.

## Validação manual pendente (ambiente limpo)

1. Instalar o `.exe` gerado numa máquina/usuário sem o PhotoVault.
2. Abrir o app, importar uma pasta e conferir galeria/miniaturas.
3. Instalar uma versão mais nova por cima (atualização) e conferir
   que o catálogo em `%APPDATA%\com.joaoestreano.photovault` permanece.
4. Desinstalar pelo Painel de Controle e conferir que os arquivos
   originais das fotos/vídeos não foram tocados.
