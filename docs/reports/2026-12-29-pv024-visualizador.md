# PV-024 — Visualizador de imagens

Data: 2026-12-29
Issue: #24 (PV-024 — Implementar visualizador de imagens)

## O que foi feito

- Comando `authorize_media`: só libera no asset protocol arquivos que
  estão no catálogo (por id; caminho arbitrário do frontend nunca é
  aceito) e devolve o caminho para `convertFileSrc`.
- Visualizador em tela cheia aberto com duplo clique/Enter numa foto,
  a partir de qualquer grade (Biblioteca, Álbuns, Tags, Favoritos):
  - navegar entre as fotos da lista atual (botões e setas do teclado),
    com contador e dimensões;
  - zoom por botões, teclas +/−, Ctrl+roda do mouse e duplo clique
    (0,25×–8×), com arrastar para mover quando ampliado;
  - ajuste à tela (botão, tecla 0 e duplo clique de volta), estado
    inicial de cada imagem;
  - botão Detalhes abre os metadados sem sair do fluxo; Esc fecha.
- Erros tratados: arquivo ausente/inacessível e formato que a WebView
  não exibe mostram mensagem compreensível, sem quebrar a grade.

## Validação

Checklist da issue, item a item:

- [x] Abrir imagem selecionada.
- [x] Navegar entre imagens.
- [x] Implementar zoom.
- [x] Implementar ajuste à tela.

Frontend: typecheck, lint e build verdes. Backend: suíte isolada
verde (comando novo é fino sobre o repositório já testado).

Não validado aqui: exibição real no Windows/WebView2
(`npm run tauri dev`), incluindo formatos como WebP/BMP.
