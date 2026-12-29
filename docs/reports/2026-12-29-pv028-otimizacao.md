# PV-028 — Otimização de indexação e carregamento

Data: 2026-12-29
Issue: #28 (PV-028 — Otimizar indexação e carregamento)

## O que foi feito

- Paginação real na galeria: `search_page` no repositório (contagem +
  `LIMIT/OFFSET`, limite limitado a 200) e comando assíncrono
  `search_media_page`. A Biblioteca carrega 120 itens por vez, mostra
  “mostrando X de Y” e tem “Carregar mais” sem duplicar itens.
- A Biblioteca não baixa mais o catálogo inteiro para montar o filtro
  de tags: usa `list_tags`. Removido também o carregamento inicial
  duplicado que existia ao lado da busca.
- Comandos pesados fora da thread da interface (`spawn_blocking`):
  importar, indexar, adicionar/sincronizar pastas monitoradas,
  duplicados (hash), atualizar metadados e busca paginada — além das
  miniaturas, que já eram assíncronas. A importação continua em lotes
  por arquivo com erro isolado, sem travar a janela.
- SQLite: migration 0004 com índices para ordenação/paginação, tipo,
  nome (NOCASE), câmera, vínculos de álbum/tag e favoritos; conexão
  com cache de páginas maior, `temp_store` em memória e mmap;
  statements de busca com cache de preparação; inserção sem a
  releitura imediata do registro.
- Memória/interface: miniaturas sob demanda com `loading="lazy"` e
  cache de promessas (PV-019), cartões memoizados para a grade não
  re-renderizar inteira a cada seleção.

## Validação

Checklist da issue, item a item:

- [x] Avaliar processamento em lotes.
- [x] Evitar bloqueio da interface.
- [x] Otimizar consultas SQLite.
- [x] Implementar paginação ou carregamento incremental.
- [x] Avaliar uso de memória.

Teste novo de paginação (total, páginas, limites). Suíte isolada
verde (29 testes) com Clippy limpo. Frontend: typecheck, lint e
build verdes.

Não validado aqui: desempenho com catálogo grande no Windows
(`npm run tauri dev` com pasta real de milhares de arquivos).
