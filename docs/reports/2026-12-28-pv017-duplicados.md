# PV-017 — Identificação de duplicados

Data: 2026-12-28
Issue: #17 (PV-017 — Implementar identificação de duplicados)

## O que foi feito

- Cálculo de hash SHA-256 do conteúdo
  (`src-tauri/src/infrastructure/hash.rs`), implementado sobre a
  biblioteca padrão, lendo o arquivo em blocos. Validado contra os
  vetores conhecidos do FIPS 180-4, incluindo um milhão de bytes.
- Comparação com os arquivos existentes: o comando
  `find_duplicates` calcula e persiste o hash das mídias catalogadas
  ainda sem hash (ausentes são puladas; arquivo ilegível vira erro no
  resumo sem bloquear os demais) e agrupa por hash idêntico
  (`group_duplicates` no domínio). Nome e caminho não definem
  duplicidade (RN-010).
- Identificação de possíveis duplicados: grupos com dois ou mais
  arquivos de mesmo conteúdo.
- Exibição ao usuário na seção Duplicados: botão de análise, grupos
  com quantidade, tamanho, trecho do SHA-256 e caminhos, estados
  vazio/carregando/erro. Nada é apagado automaticamente (RN-011);
  qualquer ação sobre originais exigiria especificação própria.

Nota de sequência: o backend de hash/duplicados entrou no commit da
PV-016 (f4d6628) junto do monitoramento, pois os arquivos eram os
mesmos; esta issue fecha com a interface, o relatório e a validação.

## Validação

Checklist da issue, item a item:

- [x] Implementar cálculo de hash.
- [x] Comparar arquivos existentes.
- [x] Identificar possíveis duplicados.
- [x] Exibir resultados ao usuário.

Testes Rust: vetores SHA-256, atualização em blocos, agrupamento só
por hash idêntico e fluxo completo com dois arquivos de mesmo
conteúdo e um diferente (hash persistido, segunda análise estável).
Frontend: typecheck, lint e build sem erros. Rust pelo CI.
