# Segurança e privacidade

## Princípios

- Privilégio mínimo.
- Permissões Tauri explícitas e restritas.
- Validação no backend de toda entrada que afete arquivos ou persistência.
- Nenhuma confiança exclusiva na validação do frontend.
- Preservação dos arquivos originais.
- Logs sem conteúdo sensível desnecessário.

## Sistema de arquivos

- Canonicalizar e validar caminhos no backend antes de operações.
- Restringir operações aos diretórios selecionados/autorizados pelo usuário.
- Tratar symlinks, traversal (`..`), caminhos inválidos e arquivos inacessíveis.
- Não executar operações destrutivas na importação/catalogação.
- Revalidar condições do arquivo no momento da operação, pois o estado pode mudar.

## Tauri

- Expor somente comandos necessários.
- Configurar capabilities e permissões mínimas.
- Não habilitar APIs amplas por conveniência.
- Validar argumentos de todos os comandos.
- Revisar dependências e plugins antes de adicioná-los.

## Dados

- Não registrar nomes de arquivos, caminhos completos ou metadados pessoais em logs sem necessidade.
- Não incluir banco real, fotos pessoais, tokens ou credenciais no Git.
- Definir comportamento claro para backup, restauração e exclusão de registros.

## Verificações antes de release

- Revisar permissões Tauri.
- Auditar dependências.
- Executar testes de validação de caminhos.
- Verificar logs e mensagens de erro.
- Testar comportamento com arquivos ausentes, movidos ou inacessíveis.

Este documento é uma linha de base e deverá ser atualizado com as ameaças e controles identificados durante a implementação.
