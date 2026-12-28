# PV-016 — Monitoramento de pastas

Data: 2026-12-28
Issue: #16 (PV-016 — Implementar monitoramento de pastas)

## O que foi feito

- Registro de diretórios monitorados: migration versionada
  `0002_watched_directory.sql` (tabela `watched_directory`, caminho
  único, instante de registro e da última sincronização), entidade e
  repositório no domínio/infraestrutura, comandos
  `list/add/remove/sync_watched_directories` e tela em Configurações
  (adicionar pelo seletor nativo, remover sem apagar o catálogo,
  sincronizar agora). Adicionar já faz a primeira sincronização.
- Detecção por varredura periódica: thread de fundo sincroniza os
  diretórios a cada 5 segundos. Arquivo novo entra no catálogo;
  removido é marcado ausente (`missing_at`) sem apagar o registro;
  arquivo que volta tem a marca limpa. Quando o catálogo muda, o
  backend emite `catalog-changed` e a galeria recarrega.
- Atualização do catálogo centralizada em
  `sync_watched_directory`, reutilizando importação/varredura das
  PV-014/PV-015; resumo inclui `markedMissing`.
- Alterações durante a indexação: a chave do registro é o caminho,
  então nada duplica; arquivo alterado/removido no meio da varredura
  vira erro no resumo ou é reconciliado no ciclo seguinte.

Limitação conhecida e registrada: a detecção é por varredura a cada
5s, não notificação instantânea do sistema operacional — suficiente
para o MVP e sem dependência externa nova.

## Validação

Checklist da issue, item a item:

- [x] Registrar diretórios monitorados.
- [x] Detectar novos arquivos.
- [x] Detectar arquivos removidos.
- [x] Atualizar catálogo.
- [x] Tratar alterações durante a indexação.

Teste Rust novo de sincronização: arquivo novo detectado, removido
marcado ausente com registro preservado e retorno limpando a marca.
Migration aplicada nos testes de banco (schema versão 2). Frontend:
typecheck, lint e build sem erros. Rust pelo CI do commit (Windows);
monitoramento na janela do Windows não validado aqui.
