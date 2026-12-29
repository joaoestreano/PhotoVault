# PV-026 — Controle de acesso ao sistema de arquivos

Data: 2026-12-29
Issue: #26 (PV-026 — Implementar controle de acesso ao sistema de arquivos)

## O que foi feito

- Novo módulo `infrastructure/access.rs`, a fronteira de validação de
  caminhos: canonicalização (resolve `.`/`..` e links simbólicos),
  confirmação de arquivo regular/diretório, recusa da raiz do disco
  como escopo de indexação/monitoramento, comparação de escopo por
  componentes (nunca prefixo textual) e limites defensivos para
  argumentos do frontend (máx. 1.000 arquivos por importação, caminho
  até 4.096 caracteres, sem NUL).
- Importação valida o caminho real canonicalizado e a extensão nele;
  indexação/monitoramento só aceitam diretório canonicalizado fora da
  raiz; a varredura recursiva não segue links e só desce/coletar o que
  continua dentro da raiz autorizada.
- Asset protocol: estático só para o cache de miniaturas; em runtime,
  libera exatamente um arquivo por vez — miniatura comprovadamente
  dentro do cache, ou mídia catalogada canonicalizada com extensão
  suportada reconferida. Nenhum diretório de mídia é liberado e não há
  comando de leitura de caminho arbitrário.
- Capabilities mínimas: removidos o plugin opener (não usado) e sua
  permissão; diálogo restrito a `dialog:allow-open`. CSP endurecida
  (sem `data:`/`blob:`, `object-src`/`base-uri`/`form-action`/
  `frame-src` em `'none'`).
- Correção incluída: a PV-023 havia declarado `search` também em
  `FavoriteRepository` por engano; removido (a busca é do
  `MediaRepository`).

## Validação

Checklist da issue, item a item:

- [x] Configurar permissões do Tauri.
- [x] Restringir diretórios autorizados.
- [x] Validar caminhos.
- [x] Impedir operações fora do escopo.
- [x] Revisar comandos expostos.

Testes novos de acesso: canonicalização/tipo errado, escopo por
componentes, travessia `..` bloqueada e fuga por link simbólico
detectada (Unix). Suíte isolada verde (26 testes) com Clippy limpo.
Frontend: typecheck, lint e build verdes.

Não validado aqui: comportamento das capabilities/CSP na janela
Windows/WebView2 (`npm run tauri dev`), incluindo seletores nativos.
