# PhotoVault

**Gerenciador desktop de fotografias e vídeos com armazenamento local, organização inteligente e privacidade como prioridade.**

![Status](https://img.shields.io/badge/status-em%20planejamento-yellow)
![Platform](https://img.shields.io/badge/platform-Windows-blue)
![Tauri](https://img.shields.io/badge/Tauri-2-orange)
![Rust](https://img.shields.io/badge/Rust-stable-black)
![React](https://img.shields.io/badge/React-TypeScript-blue)
![License](https://img.shields.io/badge/license-TBD-lightgrey)

---

## Sobre o projeto

O PhotoVault é uma aplicação desktop desenvolvida para centralizar, organizar, catalogar e visualizar fotografias e vídeos armazenados localmente no computador.

A proposta é oferecer uma experiência moderna de gerenciamento de arquivos multimídia, permitindo que o usuário organize sua biblioteca pessoal sem depender de serviços de armazenamento em nuvem.

O projeto tem como princípios fundamentais:

- **Privacidade:** os arquivos permanecem sob controle do usuário.
- **Operação local:** funcionamento sem dependência de serviços externos.
- **Organização:** gerenciamento por álbuns, tags, favoritos e metadados.
- **Desempenho:** indexação eficiente, geração de miniaturas e utilização de cache.
- **Segurança:** comunicação controlada entre frontend e backend e acesso restrito ao sistema de arquivos.
- **Manutenibilidade:** arquitetura modular, código tipado e testes automatizados.

## Objetivos

- Desenvolver uma aplicação desktop moderna utilizando tecnologias web e Rust.
- Implementar um sistema local de catalogação de arquivos multimídia.
- Criar mecanismos de indexação e pesquisa de arquivos.
- Aplicar boas práticas de arquitetura e engenharia de software.
- Implementar testes automatizados e documentação técnica.
- Disponibilizar uma versão instalável para Windows.

## Funcionalidades planejadas

### Gerenciamento de arquivos
- [ ] Importação de fotografias e vídeos.
- [ ] Indexação de diretórios locais.
- [ ] Monitoramento de pastas selecionadas.
- [ ] Identificação de arquivos duplicados por hash.
- [ ] Leitura de metadados e informações EXIF.

### Organização
- [ ] Criação e gerenciamento de álbuns.
- [ ] Organização por tags.
- [ ] Marcação de arquivos favoritos.
- [ ] Filtros por data, tipo e metadados.
- [ ] Pesquisa na biblioteca.

### Visualização
- [ ] Galeria de arquivos multimídia.
- [ ] Visualizador de imagens integrado.
- [ ] Reprodução de vídeos.
- [ ] Geração de miniaturas.
- [ ] Sistema de cache para otimização de carregamento.

### Gerenciamento e segurança
- [ ] Configurações da aplicação.
- [ ] Backup e exportação de dados de catálogo.
- [ ] Tratamento de erros e logs.
- [ ] Proteção contra operações indevidas nos arquivos originais.

### Funcionalidades futuras
- [ ] Recursos de inteligência artificial para classificação e pesquisa.
- [ ] Reconhecimento e agrupamento inteligente de imagens.

> As funcionalidades futuras não fazem parte do escopo inicial do MVP.

## Tecnologias

| Tecnologia | Responsabilidade |
|---|---|
| Tauri 2 | Aplicação desktop |
| Rust | Backend e operações locais |
| React | Interface de usuário |
| TypeScript | Tipagem e organização do frontend |
| Vite | Ferramenta de build |
| SQLite | Banco de dados local |
| Vitest | Testes do frontend |
| Rust Tests | Testes do backend |
| GitHub Actions | Integração contínua |

## Arquitetura

O projeto seguirá uma arquitetura modular em camadas, separando responsabilidades de interface, aplicação, domínio e infraestrutura.

### Visão geral

```text
PhotoVault/
│
├── .github/
│   ├── ISSUE_TEMPLATE/
│   └── workflows/
│
├── docs/
│   ├── architecture/
│   ├── database/
│   ├── security/
│   └── development/
│
├── src/
│   ├── app/
│   ├── components/
│   ├── features/
│   ├── hooks/
│   ├── services/
│   ├── stores/
│   ├── types/
│   └── styles/
│
├── src-tauri/
│   ├── capabilities/
│   ├── migrations/
│   └── src/
│       ├── commands/
│       ├── application/
│       ├── domain/
│       ├── infrastructure/
│       └── lib.rs
│
├── tests/
│
├── .gitignore
├── package.json
├── tsconfig.json
├── vite.config.ts
└── README.md
```

A estrutura poderá evoluir conforme as necessidades técnicas identificadas durante o desenvolvimento.

### Responsabilidades das camadas

- **Presentation:** interface e interação com o usuário.
- **Application:** casos de uso e coordenação das operações.
- **Domain:** regras de negócio e entidades.
- **Infrastructure:** persistência, acesso ao sistema de arquivos e integrações com recursos locais.

## Banco de dados

O PhotoVault utilizará SQLite como banco de dados local.

Entidades inicialmente previstas:

- Media
- Album
- Tag
- MediaTag
- Favorite
- Collection
- Settings

A modelagem definitiva será documentada antes da implementação das funcionalidades de persistência.

## Segurança e privacidade

A segurança será considerada desde a concepção da arquitetura.

Diretrizes:

- Privilégio mínimo para operações no sistema de arquivos.
- Validação de entradas no frontend e backend.
- Comandos Tauri específicos e controlados.
- Uso de permissões explícitas.
- Proteção contra acesso arbitrário a diretórios.
- Separação entre metadados do catálogo e arquivos originais.
- Tratamento seguro de erros.
- Ausência de dependência de armazenamento em nuvem.

## Testes e qualidade

O projeto utilizará testes automatizados para garantir confiabilidade e facilitar a manutenção.

- Vitest para testes do frontend.
- Testes unitários e de integração em Rust.
- Testes das regras de negócio.
- Testes de persistência e operações locais.
- Verificações automatizadas de build e qualidade via GitHub Actions.

## Padrões de desenvolvimento

O projeto seguirá:

- Conventional Commits.
- Organização de tarefas por GitHub Projects.
- Desenvolvimento incremental.
- Pull Requests para integração de funcionalidades.
- Code Review antes de alterações importantes.
- Documentação técnica atualizada.
- Separação entre funcionalidades, componentes e responsabilidades.

### Padrão de commits

```text
feat: adiciona importação de imagens
fix: corrige indexação de diretórios
refactor: reorganiza camada de infraestrutura
test: adiciona testes de catalogação
docs: atualiza documentação da arquitetura
chore: configura pipeline de integração contínua
```

## Desenvolvimento

O ambiente de desenvolvimento exigirá:

- Node.js em versão LTS compatível.
- Rust e Cargo.
- Ferramentas de desenvolvimento C++ e WebView2 para Windows.
- Git.
- Gerenciador de pacotes npm.

### Instalação

```bash
git clone <REPOSITORY_URL>
cd PhotoVault
npm install
```

### Execução em desenvolvimento

```bash
npm run tauri dev
```

### Testes

```bash
npm run test
```

### Build

```bash
npm run tauri build
```

Os comandos definitivos serão ajustados conforme a configuração inicial do projeto.

## Roadmap

| Etapa | Objetivo |
|---|---|
| 01 | Planejamento e documentação |
| 02 | Estruturação do repositório e ambiente |
| 03 | Arquitetura e banco de dados |
| 04 | Interface e navegação |
| 05 | Indexação e catalogação |
| 06 | Organização e pesquisa |
| 07 | Visualização multimídia |
| 08 | Segurança e otimização |
| 09 | Testes e validação |
| 10 | Build e distribuição |

## Status

**Em planejamento e estruturação.**

O desenvolvimento será realizado incrementalmente, com entregas documentadas e rastreáveis.

## Licença

A licença do projeto será definida antes da primeira distribuição pública.

---

**PhotoVault — sua biblioteca multimídia, organizada localmente e sob seu controle.**
