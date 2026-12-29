# Desenvolvimento e contribuição

## Pré-requisitos previstos

- Node.js LTS compatível com a versão do Vite/Tauri adotada.
- npm.
- Rust stable e Cargo.
- Toolchain C++ e WebView2 para desenvolvimento no Windows.
- Git.

As versões exatas serão registradas quando a aplicação for inicializada.

## Fluxo de trabalho

1. Atualizar `develop`.
2. Criar branch `feature/nome`, `fix/nome`, `refactor/nome` ou `docs/nome`.
3. Implementar uma alteração pequena e coesa.
4. Executar verificações e testes pertinentes.
5. Abrir Pull Request para `develop`.
6. Revisar checklist, documentação e impacto de segurança.
7. Integrar após validação.

## Commits

Seguir Conventional Commits:

- `feat:` nova funcionalidade
- `fix:` correção
- `refactor:` refatoração sem mudança funcional intencional
- `test:` testes
- `docs:` documentação
- `chore:` manutenção e configuração
- `build:` sistema de build
- `ci:` integração contínua

Exemplo: `feat: adiciona catalogação de imagens`

## Qualidade

- Preferir funções pequenas e responsabilidades claras.
- Evitar lógica de negócio em componentes de interface e comandos Tauri.
- Adicionar testes para regras e fluxos relevantes.
- Atualizar documentação quando contratos ou decisões mudarem.
- Não adicionar segredos, dados pessoais ou mídia privada ao repositório.

## Scripts

Os comandos definitivos serão documentados após a criação de `package.json` e do projeto Tauri. Os workflows de CI ignoram etapas ainda não configuradas.
