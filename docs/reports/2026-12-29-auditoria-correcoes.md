# Correções da auditoria pós-PV-029 — 2026-12-29

Auditoria do estado PV-001–029 (main `daa261c`) encontrou gaps reais;
João aprovou corrigir antes de divulgar o projeto. Nenhuma issue nova
foi fechada aqui: são correções sobre entregas já fechadas.

## O que foi corrigido

1. **README** reescrito para o estado real: PV-001–029 concluídas,
   PV-030–036 (testes e entrega) pendentes, funcionalidades marcadas
   conforme o código, clone com a URL real do repositório e licença
   MIT (conforme o arquivo `LICENSE`). Coleções inteligentes sem
   tela e capa de álbum não editável documentadas como pendências —
   são funcionalidades, não correções, e não foram construídas aqui.
2. **Formatação**: `npm run format` aplicado; `npm run check`
   (typecheck + lint + Prettier) verde. O CI não rodava
   `format:check`, por isso o desvio passou.
3. **`@tauri-apps/plugin-opener`** removido do frontend (sem uso;
   o backend já tinha sido limpo na PV-026).
4. **Restauração de backup transacional de ponta a ponta**: cópia,
   `integrity_check`, `foreign_key_check` e migrations de backup
   antigo rodam na mesma transação (migrations via SAVEPOINT);
   qualquer falha faz rollback e o catálogo atual permanece. Arquivo
   `.pvbackup` acima de 512 MiB é recusado antes da leitura.
   `docs/backup.md` atualizado.
5. **Miniaturas**: falha/`null` não fica mais cacheado a sessão
   inteira no frontend (próxima montagem tenta de novo); cache em
   disco poda órfãs de mídias apagadas e respeita teto de 512 MiB
   removendo as mais antigas; orientação EXIF (tag 0x0112, valores
   1–8) é lida e aplicada antes de reduzir.
6. **Log**: redação de caminho absoluto com espaços não vaza mais o
   restante (`C:\Users\João Victor\Fotos da Viagem\...` vira
   `[caminho]`).
7. **Lotes transacionais**: adicionar/remover mídias de álbum e
   associar tag a várias mídias rodam em transação única (tudo ou
   nada), incluindo a criação da tag.
8. **Filtro de datas**: validação de calendário real (rejeita
   2026-02-30, mês 13, ano bissexto tratado) e intervalo
   início ≤ fim.
9. **Galeria**: guarda de sequência — resposta lenta de filtro
   antigo não sobrescreve o resultado atual, inclusive no
   "carregar mais".

## Validação

- `npm run check` verde e build do frontend.
- Suíte Rust isolada (domínio/aplicação/infraestrutura sem Tauri):
  33 testes verdes, incluindo novos de backup com referência
  quebrada (catálogo atual intacto), orientação/órfãs de miniatura
  e redação de caminho com espaços; Clippy `-D warnings` limpo.
- Clippy para `x86_64-pc-windows-msvc` (cargo-xwin) cobrindo a
  camada de comandos Tauri.
- CI do commit final conferido verde antes de concluir.

## Não validado aqui

Janela desktop no Windows, seletores nativos, reprodução por
codec e desempenho com catálogo grande seguem para validação do
João com `npm run tauri dev`. Coleções inteligentes (tela) e capa
de álbum editável continuam pendentes como funcionalidade futura.
