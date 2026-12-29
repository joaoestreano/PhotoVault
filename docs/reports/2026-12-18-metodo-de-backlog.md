# Relatório — Método de backlog do PhotoVault

Data: 18/12/2026
Objetivo: documentar como o backlog do PhotoVault é estruturado, para instruir outra pessoa a montar um backlog no mesmo padrão.

Base da análise: as 36 issues do repositório `joaoestreano/PhotoVault` (PV-001 a PV-036, criadas em 02/12/2026), os templates em `.github/ISSUE_TEMPLATE/`, o template de Pull Request e a documentação em `docs/`. O que é observação direta está descrito como fato; agrupamentos e leituras de método estão marcados como interpretação.

## 1. Visão geral do método

O backlog é uma **lista única, numerada e sequencial de issues no GitHub**, planejada de uma vez do início ao fim do produto: da documentação de requisitos até a primeira release. Não é um backlog de ideias soltas — é um roteiro de construção em ordem de dependência. Quem executa pega a próxima issue da sequência, cumpre o checklist dela, fecha e avança.

Características centrais:

1. **Numeração própria e estável**: cada issue tem um código `PV-NNN` no título, além do número do GitHub. O código é a referência usada em conversas, relatórios e decisões ("fechar a PV-001", "próximo passo é a PV-005").
2. **Ordem numérica = ordem de execução**: as issues foram criadas já na sequência em que devem ser feitas. Dependências não são declaradas uma a uma; elas estão implícitas na numeração.
3. **Documentação antes de código**: as 4 primeiras issues são só de documentação (requisitos, arquitetura, regras). O código só começa na PV-005.
4. **Uma issue = uma entrega coesa**: cada issue cobre um bloco fechado de trabalho (ex.: "Implementar importação de arquivos"), nem tão grande que vire projeto, nem tão pequena que vire tarefa de minutos.
5. **Checklist como critério de conclusão**: o corpo da issue é uma lista de itens verificáveis (`- [ ]`). A issue fecha quando todos os itens estão cumpridos e validados.
6. **Prioridade por label**: `priority: critical`, `priority: high` ou `priority: medium`, indicando o que é estrutural/risco, o que é caminho crítico e o que pode esperar.
7. **Validação antes de fechar**: item cumprido no papel não basta; confere-se item a item contra a entrega real (documento, código, teste) e só então a issue é fechada, com comentário registrando a validação.

## 2. Estrutura em fases

Interpretação do agrupamento das 36 issues pela ordem numérica:

| Fase                                  | Issues          | Conteúdo                                                                                                                                                 |
| ------------------------------------- | --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1. Documentação e fundação conceitual | PV-001 a PV-004 | Requisitos funcionais, requisitos não funcionais, arquitetura, regras de desenvolvimento                                                                 |
| 2. Fundação técnica                   | PV-005 a PV-008 | Inicializar Tauri 2, configurar React/TypeScript/Vite, estrutura modular em camadas, qualidade de código (lint/format)                                   |
| 3. Dados                              | PV-009 e PV-010 | Modelagem do banco SQLite, persistência local (conexão, migrations, repositórios, testes)                                                                |
| 4. Interface base                     | PV-011 a PV-013 | Layout principal, componentes reutilizáveis, experiência da galeria                                                                                      |
| 5. Funcionalidades centrais           | PV-014 a PV-025 | Importação, indexação, monitoramento de pastas, duplicados, EXIF, miniaturas, álbuns, tags, favoritos, filtros/pesquisa, visualizador de imagens, vídeos |
| 6. Segurança, robustez e desempenho   | PV-026 a PV-029 | Controle de acesso ao sistema de arquivos, logs/erros, otimização, backup/exportação                                                                     |
| 7. Testes                             | PV-030 a PV-033 | Testes de frontend, backend, segurança, integração/aceitação                                                                                             |
| 8. Entrega                            | PV-034 a PV-036 | Pipeline CI/CD, instalador Windows, primeira release                                                                                                     |

Leitura do método: a sequência segue o caminho de um produto desktop local — primeiro decidir e documentar, depois montar a base, depois os dados, depois a tela, depois as funcionalidades em ordem de valor (importar antes de organizar; organizar antes de pesquisar/visualizar), então endurecer (segurança/desempenho), testar e só no fim empacotar e publicar.

## 3. Anatomia de uma issue

### Título

Formato: `PV-NNN — <verbo no infinitivo> <objeto>`

Exemplos reais:

- `PV-001 — Definir requisitos funcionais`
- `PV-014 — Implementar importação de arquivos`
- `PV-026 — Implementar controle de acesso ao sistema de arquivos`
- `PV-036 — Preparar primeira release`

Verbos usados conforme a fase: _Definir/Documentar_ (documentação), _Inicializar/Configurar/Modelar_ (fundação), _Desenvolver/Implementar_ (funcionalidade), _Otimizar/Realizar/Gerar/Preparar_ (robustez, testes e entrega). O título diz a entrega, não a tarefa interna.

### Corpo

O corpo é **somente um checklist** de 3 a 8 itens (média de ~5; 177 itens no total), cada um começando com verbo e descrevendo um resultado verificável:

```markdown
- [ ] Permitir seleção de arquivos.
- [ ] Validar extensões suportadas.
- [ ] Validar existência dos arquivos.
- [ ] Registrar mídias no catálogo.
- [ ] Tratar erros de importação.
```

Regras observadas nos itens:

- Um item = uma capacidade ou verificação, não um passo de implementação detalhado.
- Itens de erro/borda aparecem explicitamente ("Tratar erros...", "Tratar arquivos sem EXIF", "Evitar registros duplicados") — caminho feliz e caminho de falha entram no mesmo checklist.
- O último item costuma ser de validação ("Validar build", "Validar execução desktop", "Testar em ambiente limpo").
- Não há descrição longa, estimativa, prazo nem responsável no corpo da issue.

### Labels

- `priority: critical` — 1 issue: PV-026 (controle de acesso ao sistema de arquivos). Reservado ao item de maior risco.
- `priority: high` — 17 issues: fundação, dados, funcionalidades centrais e testes. É o caminho crítico.
- `priority: medium` — 15 issues: importante, mas não bloqueia o essencial.
- `status: ready` — apenas nas 4 primeiras (PV-001 a PV-004), marcando o que está pronto para executar agora. Interpretação: o status marca a "frente atual" do backlog; conforme as fases avançam, o `status: ready` deve migrar para as próximas issues.
- 3 issues estão sem label de prioridade (PV-010, PV-022 e PV-025) — inconsistência a corrigir ao replicar o método: toda issue deve nascer com prioridade.

Não há milestones, assignees, datas nem estimativas de esforço: o controle é por sequência e checklist, não por cronograma.

## 4. Templates e processo ao redor do backlog

O repositório tem templates para issues novas fora do roteiro inicial, em `.github/ISSUE_TEMPLATE/`:

- **Task** (`task.md`): título `chore: `, label `chore`, seções Descrição, Motivação, Critérios de conclusão (checklist) e Dependências.
- **Feature** (`feature_request.md`): título `feat: `, label `feature`, seções Objetivo, Escopo, Critérios de aceite (checklist), Considerações técnicas, Fora do escopo e Documentação relacionada.
- **Bug report** (`bug_report.md`) e `config.yml`.

Observação: as 36 issues do backlog inicial não seguem esses templates (só checklist, sem seções). Os templates servem para o que surgir depois — tarefa nova, funcionalidade nova, bug — sem quebrar o padrão de critérios em checklist.

O fechamento de uma issue se conecta ao Pull Request pelo template `.github/PULL_REQUEST_TEMPLATE.md`: resumo, tipo de alteração, `Closes #<número>`, implementação/camadas afetadas, checklist de validação (testes, build, lint, documentação, sem segredos) e checklist de segurança/privacidade. Ou seja: a issue define o "o quê" em checklist; o PR comprova o "feito" em checklist.

A documentação em `docs/` (architecture, database, development, requirements, security) é a fonte de verdade que as issues de documentação produzem e que as issues de código devem respeitar. Decisão técnica relevante muda o documento correspondente e, se tiver impacto arquitetural, gera um ADR em `docs/architecture/decisions/`.

Desde 17/12/2026, cada atualização no projeto também gera um **relatório em `docs/reports/AAAA-MM-DD-<tema>.md`**, documentando o que foi feito, o estado resultante e os próximos passos (este arquivo é um exemplo).

## 5. Como replicar o método em outro projeto

Passo a passo para montar um backlog no mesmo padrão:

1. **Defina o produto em uma frase** e o escopo da primeira versão. O backlog cobre só essa versão, do primeiro documento à primeira release.
2. **Liste as fases na ordem de dependência**: documentação/decisões → fundação técnica → dados → interface base → funcionalidades centrais (em ordem de valor para o usuário) → segurança/robustez/desempenho → testes → entrega/release. Ajuste as fases ao tipo de produto, mantendo a lógica: decidir antes de construir, base antes de funcionalidade, funcionalidade antes de endurecer, testar antes de publicar.
3. **Quebre cada fase em issues de entrega coesa**: uma issue por bloco que pode ser concluído e validado de uma vez. Se uma issue precisa de mais de ~8 itens de checklist, provavelmente são duas issues.
4. **Numere tudo em sequência** com um prefixo do projeto (`XX-001`, `XX-002`, ...) no título, na ordem exata de execução. A numeração é o mapa de dependências: ninguém começa a issue N+1 se ela depende da N ainda aberta, salvo decisão explícita registrada.
5. **Escreva o título como entrega**: `XX-NNN — <verbo> <objeto>`.
6. **Escreva o corpo só com checklist verificável** (3 a 8 itens): capacidades, tratamento de erros/bordas e um item final de validação. Nada de texto corrido: se precisa explicar, o lugar é a documentação em `docs/`, referenciada pela issue.
7. **Atribua prioridade a toda issue** (`critical` só para o maior risco; `high` para caminho crítico; `medium` para o resto) e marque com `status: ready` apenas a frente atual executável.
8. **Execute em ordem, uma frente por vez**: pegue a próxima issue da sequência, cumpra o checklist, valide item a item contra a entrega real, registre a validação em comentário na issue, marque os itens e feche como concluída.
9. **Conecte código e issue via PR** com `Closes #<número>` e checklist de validação/segurança no template.
10. **Documente cada atualização** com relatório datado em `docs/reports/`, e mantenha `docs/` como fonte de verdade (ADR para decisão arquitetural).
11. **Issue nova fora do roteiro** entra pelos templates (Task/Feature/Bug), recebe o próximo código da sequência se fizer parte do plano, ou label própria (`chore`/`feature`) se for avulsa — sem renumerar o que já existe.

### Modelo de issue do backlog

```markdown
Título: XX-014 — Implementar importação de arquivos
Labels: priority: high

- [ ] Permitir seleção de arquivos.
- [ ] Validar extensões suportadas.
- [ ] Validar existência dos arquivos.
- [ ] Registrar mídias no catálogo.
- [ ] Tratar erros de importação.
- [ ] Validar o fluxo completo de importação.
```

## 6. Pontos fortes e limites do método

Pontos fortes:

- **Previsibilidade**: dá para saber, a qualquer momento, o que já foi feito, o que é o próximo passo e o que falta até a release, só olhando a sequência.
- **Baixo custo de gestão**: sem estimativas, prazos ou reuniões de refinamento; o checklist é o contrato de conclusão.
- **Qualidade embutida**: erros, segurança, testes e documentação têm issues próprias, não são "depois a gente vê".
- **Rastreabilidade**: código `PV-NNN` + checklist + comentário de validação + relatório em `docs/reports/` contam a história do projeto.

Limites e cuidados ao replicar:

- O plano inteiro é desenhado no início; se o escopo mudar muito, a sequência precisa ser revista sem renumerar (códigos são referência estável).
- Dependências implícitas funcionam para equipe pequena; com várias pessoas em paralelo, vale declarar dependências e usar o `status: ready` para liberar frentes simultâneas.
- Sem estimativa de esforço, o método não prevê data de entrega — ele controla ordem e conclusão, não cronograma.
- Manter a disciplina das labels: toda issue com prioridade, `status: ready` só na frente atual (hoje há 3 issues sem prioridade).
- Checklist curto exige entrega bem delimitada; issue grande demais vira checklist genérico e perde o poder de validação.

## 7. Estado atual (18/12/2026)

- PV-001 fechada e validada em 17/12/2026.
- PV-002 e PV-004 conferidas completas; PV-003 aguardando validação do diagrama de arquitetura para fechar a fase de documentação.
- Próxima frente após a documentação: PV-005 (inicializar Tauri 2) e PV-006 (React/TypeScript/Vite).
