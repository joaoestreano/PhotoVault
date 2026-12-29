# PV-019 — Geração de miniaturas

Data: 2026-12-29
Issue: #19 (PV-019 — Implementar geração de miniaturas)

## O que foi feito

- Serviço de thumbnails em `src-tauri/src/infrastructure/thumbnails.rs`,
  usando a crate `image` só com os formatos que o catálogo aceita
  (jpeg, png, gif, webp, bmp).
- Tamanho/formato definidos: JPEG qualidade 80, teto de 320×320 px,
  proporção preservada e sem ampliar imagens menores.
- Cache em disco no diretório de dados do app (`thumbnails/`), nome
  derivado de id + tamanho + mtime do original; original alterado gera
  nome novo e a miniatura antiga da mídia é removida. Escrita em
  arquivo temporário com rename, sem JPEG parcial no cache. O caminho
  é persistido em `media.thumbnail_path`.
- Comando `get_thumbnail` assíncrono (geração fora da thread da
  interface). Vídeo e arquivo ausente devolvem `None`; falha de
  decodificação devolve erro tratável e o cartão mantém o placeholder.
- Exibição pelo asset protocol do Tauri (`convertFileSrc`), com CSP
  restritiva e escopo liberado só para o diretório de cache (e o
  arquivo gerado). Revisão completa de acesso é a PV-026.
- Galeria: cartão mostra a miniatura real com `loading="lazy"` e volta
  ao placeholder se a imagem falhar ao carregar.

## Validação

Checklist da issue, item a item:

- [x] Criar serviço de thumbnails.
- [x] Gerar miniaturas de imagens.
- [x] Definir tamanhos e formatos.
- [x] Implementar armazenamento em cache.
- [x] Tratar falhas de processamento.

Testes Rust novos: gerar 800×400 → 320×160, reuso de cache, caminho
persistido, imagem menor sem ampliação, imagem corrompida como erro,
vídeo sem miniatura e id inexistente como erro. Suíte isolada sem
Tauri: 21 testes verdes e Clippy `-D warnings` limpo. Frontend:
typecheck, lint e build verdes.

Não validado aqui: janela desktop e asset protocol no Windows do
João (`npm run tauri dev`).
