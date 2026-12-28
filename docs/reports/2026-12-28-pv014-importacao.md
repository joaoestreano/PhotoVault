# PV-014 — Importação de arquivos

Data: 2026-12-28
Issue: #14 (PV-014 — Implementar importação de arquivos)

## O que foi feito

- Seleção de arquivos pelo seletor nativo (plugin oficial
  `tauri-plugin-dialog` + `@tauri-apps/plugin-dialog`, permissão
  `dialog:default`), com filtro de fotos e vídeos e seleção múltipla.
  Botão "Importar arquivos" na barra da galeria e no estado vazio.
- Validação no backend (`src-tauri/src/infrastructure/files.rs`):
  arquivo precisa existir, ser arquivo e ter extensão suportada —
  fotos `jpg jpeg png gif webp bmp`, vídeos `mp4 mov mkv webm avi
m4v` (classificação em `src-tauri/src/application/catalog.rs`, sem
  diferenciar maiúsculas). O filtro do seletor é só conveniência; a
  regra vale no comando `import_files`.
- Registro no catálogo SQLite com caminho absoluto, nome, tipo,
  tamanho e instante de importação (ISO 8601 UTC). Importar é
  catalogar: o original não é movido, renomeado nem alterado.
  Reimportar o mesmo caminho não duplica; se estava marcado ausente,
  a marca é limpa.
- Tratamento de erros por arquivo: a importação continua nos demais
  e o resumo volta com importados, já catalogados e erros (caminho +
  motivo), exibido em toast ou modal de resultado.

Hash (PV-017) e metadados EXIF (PV-018) ainda não são lidos na
importação; entram nas respectivas issues com preenchimento do que já
estiver catalogado.

## Validação

Checklist da issue, item a item:

- [x] Permitir seleção de arquivos.
- [x] Validar extensões suportadas.
- [x] Validar existência dos arquivos.
- [x] Registrar mídias no catálogo.
- [x] Tratar erros de importação.

Testes Rust novos: classificação de extensões, conversão ISO 8601 e
importação com arquivo válido, extensão inválida, arquivo inexistente
e reimportação sem duplicar. Frontend: typecheck, lint e build sem
erros. Rust/Clippy/testes pelo CI do commit (Windows); janela e
seletor nativo no Windows de João não validados aqui
(`npm run tauri dev`).
