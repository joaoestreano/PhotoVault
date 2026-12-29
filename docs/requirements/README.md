# PhotoVault — Requisitos do Produto

**Versão:** 1.1  
**Status:** Especificação atualizada conforme decisões aprovadas em 02/12/2026  
**Plataforma inicial:** Windows 10 e Windows 11

## 1. Visão do produto

PhotoVault é uma aplicação desktop local-first para catalogar, visualizar e organizar fotografias e vídeos. O catálogo e seus dados organizacionais ficam localmente em SQLite. A aplicação deve preservar os arquivos originais: catalogar, gerar miniaturas, organizar em álbuns e identificar duplicados não pode alterar ou excluir os originais.

## 2. Decisões de produto confirmadas

| Tema                     | Decisão                                                                            |
| ------------------------ | ---------------------------------------------------------------------------------- |
| Arquivos movidos         | Detectar e tentar localizar automaticamente; se não localizar, marcar como ausente |
| HDs externos e pendrives | Suporte planejado para versão futura; fora do MVP                                  |
| Álbuns                   | Coleções virtuais e opção de exportar/copiar seus arquivos para pastas físicas     |
| Duplicados               | Hash SHA-256 do conteúdo                                                           |
| Sistemas operacionais    | Windows 10 e Windows 11 no lançamento inicial                                      |

## 3. Objetivos do MVP

- Importar arquivos individuais e diretórios locais.
- Catalogar imagens e vídeos suportados.
- Extrair metadados disponíveis e gerar miniaturas.
- Persistir catálogo, álbuns, tags e favoritos em SQLite.
- Exibir galeria, visualizar imagens e reproduzir vídeos suportados.
- Pesquisar e filtrar itens catalogados.
- Identificar duplicados por SHA-256.
- Detectar arquivos ausentes e tentar localizar automaticamente arquivos movidos.
- Permitir relocalização manual quando a busca automática não encontrar o arquivo.
- Criar álbuns virtuais e copiar/exportar seus arquivos para uma pasta física escolhida.
- Fazer backup e restauração do catálogo.
- Funcionar offline após a instalação.

## 4. Fora do MVP

- Suporte oficial a Linux e macOS.
- Suporte dedicado a HDs externos, pendrives e outros volumes removíveis. A implementação futura deverá tratar desconexões e mudanças de letra/unidade.
- Monitoramento contínuo de pastas em tempo real.
- Classificação por inteligência artificial, reconhecimento visual e busca semântica.
- Sincronização em nuvem ou entre dispositivos.

## 5. Princípios e critérios de aceite

1. **Não destrutivo:** importar, indexar, gerar miniaturas, detectar duplicados e organizar álbuns não pode mover, renomear, editar ou excluir arquivos originais.
2. **Exportação explícita:** copiar arquivos de um álbum para uma pasta física só ocorre após ação explícita do usuário, com destino informado e resultado apresentado.
3. **Integridade:** SHA-256 deve ser calculado sobre o conteúdo do arquivo; arquivos com o mesmo hash são considerados duplicados com alta confiança.
4. **Relocalização segura:** a busca automática não deve atualizar silenciosamente a referência para um arquivo apenas porque o nome coincide. Deve validar a identidade do conteúdo, preferencialmente pelo SHA-256, antes de confirmar a relocalização.
5. **Falha transparente:** se a busca automática não encontrar uma correspondência segura, o item permanece catalogado e é marcado como ausente, com opção de relocalização manual.
6. **Compatibilidade:** a versão inicial será construída e testada para Windows 10 e Windows 11.
7. **Privacidade:** dados do catálogo permanecem locais; nenhuma sincronização ou envio de mídia à nuvem faz parte do MVP.

## 6. Premissas

- O usuário concede acesso às pastas que deseja catalogar.
- A disponibilidade de metadados depende do formato e do arquivo de origem.
- O suporte a codecs de vídeo depende dos formatos efetivamente implementados e disponíveis no ambiente.
- A cópia/exportação de álbuns requer espaço suficiente no destino; a aplicação deve informar falhas sem comprometer os originais.
- A busca automática por arquivos movidos pode exigir uma varredura em diretórios escolhidos pelo usuário e pode levar tempo em bibliotecas grandes.

## 7. Rastreabilidade

Os requisitos funcionais estão em `functional.md`; os requisitos não funcionais, em `non-functional.md`; as regras de negócio, em `business-rules.md`; e os termos do domínio, em `glossary.md`.
