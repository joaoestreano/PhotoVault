# PV-032 — Testes de segurança

Data: 2026-12-30

## Entrega

- Novo `src-tauri/tests/security.rs` (5 testes).
- Validação de caminhos: travessia `..`, tipo errado (pasta como arquivo e vice-versa), caminho vazio e com NUL recusados; escopo por componentes.
- Permissões: capabilities só com `core:default` e diálogos nativos (sem fs/shell/opener/http); CSP restritiva e asset protocol limitado às miniaturas conferidos no `tauri.conf.json`.
- Entradas inválidas: busca parametrizada resiste a tentativas de injeção SQL e curingas sem vazar registros nem quebrar a tabela.
- Exposição de dados: log sanitizado não contém caminho completo (Windows com espaços e Unix).
- Dependências: manifests sem o opener removido; revisão contínua no workflow `Dependency security` (npm audit + cargo audit) e Dependabot semanal. O `npm audit` local não rodou neste ambiente (endpoint de auditoria indisponível); o workflow no GitHub é a evidência.

## Validação

- 5 testes de segurança verdes na suíte isolada; CI no Windows roda a suíte completa.
- Não validado aqui: CSP/capabilities em runtime na janela do Windows.
