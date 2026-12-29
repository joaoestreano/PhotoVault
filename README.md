# PhotoVault

**Gerenciador desktop local-first de fotos e vídeos: cataloga, organiza e visualiza sua biblioteca sem nuvem e sem tocar nos arquivos originais.**

![Status](https://img.shields.io/badge/status-em%20desenvolvimento-blue)
![Platform](https://img.shields.io/badge/platform-Windows-blue)
![Tauri](https://img.shields.io/badge/Tauri-2-orange)
![Rust](https://img.shields.io/badge/Rust-stable-black)
![React](https://img.shields.io/badge/React-TypeScript-blue)
![License](https://img.shields.io/badge/license-MIT-green)

## Sobre

Aplicação desktop (Tauri 2 + Rust + React/TypeScript + SQLite) para
centralizar, organizar, catalogar e visualizar fotografias e vídeos
armazenados localmente. Os arquivos permanecem onde estão: o
PhotoVault guarda apenas o catálogo (registros, álbuns, tags,
favoritos, metadados) num banco SQLite local.

Princípios: privacidade e operação 100% local, originais nunca
alterados ou apagados automaticamente, acesso ao sistema de arquivos
com privilégio mínimo e comunicação frontend/backend só por comandos
Tauri validados.

## Estado atual

Backlog em issues `PV-001` a `PV-036`, executado em ordem:

- **PV-001 a PV-029 concluídas** — documentação, fundação técnica,
  modelo e persistência SQLite, interface, galeria, importação,
  indexação, monitoramento de pastas, duplicados por SHA-256, EXIF,
  miniaturas com cache, álbuns, tags, favoritos, filtros/pesquisa,
  visualizador de fotos, player de vídeo, controle de acesso, logs e
  erros padronizados, otimização e backup/exportação do catálogo.
- **PV-030 a PV-036 pendentes** — testes e entrega (instalador).
  Ícones definitivos também entram antes do instalador.
- Pendências conhecidas fora do backlog fechado: coleções
  inteligentes existem no modelo/domínio, mas ainda sem tela; capa de
  álbum ainda não é editável na interface.

Cada entrega tem relatório em [`docs/reports/`](docs/reports/).

## Funcionalidades

### Biblioteca e arquivos

- [x] Importação de fotos e vídeos pelo seletor nativo, sem copiar nem alterar originais.
- [x] Indexação recursiva de pastas e monitoramento de pastas autorizadas (arquivo removido vira "ausente", sem apagar o registro).
- [x] Duplicados por SHA-256, apenas exibidos — nada é apagado automaticamente.
- [x] Metadados e EXIF: data de captura, dimensões, fabricante/modelo da câmera.
- [x] Miniaturas JPEG com cache em disco (com poda de órfãs e teto de tamanho) e orientação EXIF aplicada; vídeos usam placeholder.

### Organização e busca

- [x] Álbuns manuais, tags e favoritos.
- [x] Pesquisa e filtros combináveis: nome/caminho, tipo, período, tag, câmera, favoritos e ausentes.
- [x] Galeria paginada em lotes.

### Visualização

- [x] Visualizador de fotos em tela cheia com zoom, navegação por setas e detalhes.
- [x] Player de vídeo integrado (play/pause, posição, ±10s, volume, velocidade, tela cheia). Formatos/codecs dependem do WebView2.

### Segurança, erros e backup

- [x] Capabilities mínimas, CSP restritiva e acesso a mídia só para arquivos catalogados.
- [x] Erros padronizados e log local com rotação e redação de caminhos.
- [x] Backup/exportação do catálogo em `.pvbackup` (manifesto + SHA-256), com restauração transacional e backup de segurança prévio. O backup **não** inclui fotos/vídeos originais nem miniaturas — detalhes em [`docs/backup.md`](docs/backup.md).

### Fora do escopo atual

- [ ] IA para classificação/pesquisa e reconhecimento de imagens.
- [ ] Miniaturas de vídeo, coleções inteligentes na interface e capa de álbum editável.

## Tecnologias

| Tecnologia         | Responsabilidade                                                          |
| ------------------ | ------------------------------------------------------------------------- |
| Tauri 2            | Aplicação desktop e fronteira de comandos                                 |
| Rust               | Backend, arquivos, hash, EXIF, miniaturas e backup                        |
| React + TypeScript | Interface                                                                 |
| Vite               | Build do frontend                                                         |
| SQLite (rusqlite)  | Catálogo local, migrations versionadas                                    |
| GitHub Actions     | CI: frontend (typecheck/lint/build) e Rust no Windows (fmt/Clippy/testes) |

## Arquitetura

Camadas com dependência `commands → application → domain`;
`infrastructure` implementa as interfaces do domínio (SQLite,
arquivos, EXIF, hash, miniaturas, backup, logs). O frontend nunca
acessa arquivos nem banco diretamente. Detalhes em
[`docs/architecture/`](docs/architecture/) e modelo de dados em
[`docs/database/`](docs/database/).

```text
src/            frontend React/TypeScript (app, components, features, services, types, styles)
src-tauri/src/  backend Rust (commands, application, domain, infrastructure)
src-tauri/migrations/  migrations SQLite versionadas
docs/           requisitos, arquitetura, banco, backup e relatórios por entrega
```

## Desenvolvimento

Pré-requisitos: Node.js LTS, Rust/Cargo, Git e, no Windows,
ferramentas C++ e WebView2.

```bash
git clone https://github.com/joaoestreano/PhotoVault.git
cd PhotoVault
npm install
npm run tauri dev
```

Verificações:

```bash
npm run check   # typecheck + lint + formatação (Prettier)
npm run build   # build do frontend
cargo test --manifest-path src-tauri/Cargo.toml
```

Padrões: Conventional Commits, Semantic Versioning e relatório de
cada atualização em `docs/reports/`.

## Licença

MIT — veja [LICENSE](LICENSE).

---

**PhotoVault — sua biblioteca multimídia, organizada localmente e sob seu controle.**
