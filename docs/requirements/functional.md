# Requisitos Funcionais

**Versão:** 1.1 — decisões aprovadas em 02/12/2026

| ID     | Requisito                                  | Prioridade | Critério resumido de aceite                                                                                                                        |
| ------ | ------------------------------------------ | ---------- | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| RF-001 | Importar arquivos individuais              | Must       | Usuário seleciona arquivos locais; originais permanecem intactos                                                                                   |
| RF-002 | Importar diretórios                        | Must       | Usuário seleciona diretório e o sistema cataloga arquivos compatíveis encontrados                                                                  |
| RF-003 | Catalogar imagens e vídeos                 | Must       | Itens suportados são registrados no catálogo                                                                                                       |
| RF-004 | Extrair metadados                          | Must       | Metadados disponíveis são extraídos sem alterar o arquivo                                                                                          |
| RF-005 | Gerar miniaturas                           | Must       | Miniaturas são armazenadas como derivados regeneráveis                                                                                             |
| RF-006 | Exibir galeria                             | Must       | Itens catalogados são apresentados em uma galeria                                                                                                  |
| RF-007 | Visualizar imagens                         | Must       | Imagens suportadas podem ser abertas no visualizador                                                                                               |
| RF-008 | Reproduzir vídeos                          | Should     | Vídeos com formato/codec suportado podem ser reproduzidos                                                                                          |
| RF-009 | Gerenciar álbuns                           | Must       | Usuário cria, renomeia e remove álbuns virtuais e adiciona/remove itens sem alterar originais                                                      |
| RF-010 | Gerenciar tags                             | Should     | Usuário cria tags e associa/remove tags dos itens                                                                                                  |
| RF-011 | Marcar favoritos                           | Should     | Usuário marca e desmarca itens como favoritos                                                                                                      |
| RF-012 | Pesquisar por nome                         | Must       | Busca retorna itens pelo nome registrado                                                                                                           |
| RF-013 | Filtrar itens                              | Must       | Usuário filtra por tipo e datas disponíveis                                                                                                        |
| RF-014 | Identificar duplicados                     | Must       | Sistema calcula SHA-256 e agrupa itens com hash idêntico                                                                                           |
| RF-015 | Detectar arquivos ausentes                 | Must       | Sistema identifica referências cujo caminho não está acessível                                                                                     |
| RF-016 | Localizar automaticamente arquivos movidos | Should     | Diante de referência ausente, o sistema procura correspondência em locais de busca autorizados e confirma por SHA-256 antes de atualizar o caminho |
| RF-017 | Relocalizar arquivo manualmente            | Must       | Usuário escolhe o arquivo correto quando a busca automática falha                                                                                  |
| RF-018 | Exportar/copiar álbum para pasta física    | Should     | Usuário escolhe destino; sistema copia os arquivos do álbum, preserva os originais e apresenta resumo de sucesso/falhas                            |
| RF-019 | Exportar e restaurar catálogo              | Should     | Usuário consegue gerar backup e restaurar dados do catálogo conforme procedimento documentado                                                      |
| RF-020 | Configurar preferências                    | Should     | Preferências suportadas podem ser alteradas e persistidas                                                                                          |
| RF-021 | Funcionar sem conexão                      | Must       | Importação, catalogação, organização e visualização local não dependem de internet                                                                 |
| RF-022 | Restringir suporte inicial ao Windows      | Must       | Build e testes de lançamento têm como alvo Windows 10 e Windows 11                                                                                 |

## Detalhamento dos requisitos novos/alterados

### RF-014 — Identificar duplicados por SHA-256

- Calcular SHA-256 a partir dos bytes do conteúdo do arquivo.
- Não usar nome, extensão, tamanho ou caminho como prova final de duplicidade.
- Mesmo conteúdo em caminhos diferentes deve produzir o mesmo hash.
- O processo deve informar progresso ou permitir acompanhamento em bibliotecas grandes.
- A identificação não deve excluir nem modificar arquivos.

### RF-016 — Localizar automaticamente arquivos movidos

- Quando um caminho catalogado deixar de existir, marcar o item como potencialmente ausente.
- Procurar em diretórios locais que o usuário tenha autorizado para busca.
- Usar metadados como nome e tamanho apenas para reduzir candidatos; validar a correspondência pelo SHA-256 quando possível.
- Atualizar o caminho catalogado somente após correspondência segura.
- Se houver mais de um candidato com o mesmo conteúdo, registrar a ambiguidade e não escolher arbitrariamente.
- Se não houver correspondência, manter o estado ausente e oferecer relocalização manual.
- A busca não pode mover, renomear, copiar ou excluir arquivos.

### RF-018 — Exportar/copiar álbum

- Exportar significa copiar os arquivos associados ao álbum para uma pasta física escolhida pelo usuário.
- A operação deve preservar a estrutura/nomeação conforme opção definida na interface; conflitos de nomes devem ser tratados explicitamente.
- A operação não altera a associação virtual do álbum nem o local dos originais.
- Exibir resumo com arquivos copiados, ignorados e com falha.
- A exclusão de originais não faz parte dessa funcionalidade.

### RF-022 — Plataforma inicial

- O produto será desenvolvido, empacotado e validado para Windows 10 e Windows 11.
- Linux e macOS não são plataformas suportadas na primeira versão.
- A arquitetura pode evitar acoplamento desnecessário ao Windows, mas não deve prometer compatibilidade não testada.
