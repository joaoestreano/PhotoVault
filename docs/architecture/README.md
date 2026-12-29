# Arquitetura do PhotoVault

## 1. Visão geral

PhotoVault é uma aplicação desktop local-first para catalogação e visualização de fotografias e vídeos. A interface utiliza React + TypeScript; operações privilegiadas e integração com o sistema operacional ficam no backend Rust via Tauri 2; os metadados do catálogo são persistidos em SQLite.

## 2. Princípios

- Separação de responsabilidades.
- Dependências apontando para regras de domínio, não para detalhes de infraestrutura.
- Operações de sistema de arquivos concentradas no backend.
- Contratos explícitos entre frontend e comandos Tauri.
- Persistência local e funcionamento sem serviços de nuvem.
- Testabilidade e documentação das decisões.

## 3. Camadas

### Presentation

Componentes React, páginas, navegação, estados de interface e acessibilidade.

### Application

Casos de uso, coordenação de fluxos e validação de regras de aplicação.

### Domain

Entidades, objetos de valor, regras e interfaces independentes de tecnologia.

### Infrastructure

Implementações de repositórios, SQLite, sistema de arquivos, leitura de metadados, thumbnails e logging.

## 4. Fronteira Tauri

O frontend não deve acessar diretamente o sistema de arquivos ou o banco de dados. Deve solicitar operações por comandos Tauri explicitamente registrados. Cada comando deve validar seus argumentos e delegar a lógica a um caso de uso/serviço apropriado.

## 5. Organização inicial sugerida

```text
src/
  app/
  components/
  features/
  hooks/
  services/
  stores/
  types/
  styles/

src-tauri/
  capabilities/
  migrations/
  src/
    commands/
    application/
    domain/
    infrastructure/
```

A estrutura é uma referência inicial. A organização final deve refletir os módulos reais, evitando abstrações sem necessidade.

## 6. Fluxo de importação conceitual

1. Usuário escolhe arquivos ou diretórios.
2. Frontend solicita a operação ao backend.
3. Backend valida escopo e caminhos.
4. Caso de uso identifica e processa os arquivos suportados.
5. Metadados são persistidos no catálogo.
6. A interface recebe resultado e apresenta o estado da operação.

A importação inicial deve catalogar arquivos sem mover, renomear ou modificar os originais.

## 7. Decisões

Decisões arquiteturais relevantes devem ser registradas em `decisions/` usando o modelo ADR.

## 8. Diagrama de arquitetura

```mermaid
flowchart TB
    subgraph FE["Frontend — React + TypeScript (src/)"]
        PRES["Presentation<br/>componentes, páginas, navegação,<br/>estados de interface, acessibilidade"]
        FESVC["services/ + types/<br/>contratos tipados dos comandos"]
        PRES --> FESVC
    end

    subgraph TAURI["Fronteira Tauri 2 — comandos explícitos registrados"]
        CMD["commands/<br/>valida argumentos e delega<br/>ao caso de uso"]
    end

    subgraph BE["Backend — Rust (src-tauri/src/)"]
        APP["Application<br/>casos de uso, coordenação<br/>de fluxos, validação"]
        DOM["Domain<br/>entidades, objetos de valor,<br/>regras e interfaces"]
        INFRA["Infrastructure<br/>repositórios, SQLite, arquivos,<br/>metadados, thumbnails, logging"]
        APP --> DOM
        INFRA -. implementa interfaces .-> DOM
        APP --> INFRA
    end

    subgraph LOCAL["Máquina do usuário (local-first)"]
        DB[("SQLite<br/>catálogo de metadados")]
        FS["Sistema de arquivos<br/>fotos e vídeos originais<br/>(sem mover/renomear na importação)"]
    end

    FESVC -- "invoke (comando Tauri)" --> CMD
    CMD --> APP
    INFRA --> DB
    INFRA --> FS

    USER["Usuário"] --> PRES
```

Como ler o diagrama:

- O frontend nunca acessa arquivos nem banco diretamente (seção 4): tudo passa pelos comandos Tauri registrados, que validam argumentos e delegam ao caso de uso.
- As dependências apontam para o Domain (seção 2): Application usa as regras; Infrastructure implementa as interfaces do Domain (seta tracejada = implementação, não dependência de regra).
- Local-first (ADR 0002): catálogo em SQLite local, arquivos originais intocados na importação (seção 6) e nenhum serviço de nuvem.
- O fluxo de importação (seção 6) percorre: usuário escolhe arquivos, Presentation solicita via comando Tauri, o caso de uso valida escopo e caminhos e processa, Infrastructure persiste os metadados e a interface recebe o resultado.
