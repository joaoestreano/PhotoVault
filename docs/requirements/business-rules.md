# Regras de Negócio

**Versão:** 1.1 — decisões aprovadas em 02/12/2026

| ID     | Regra                                                                                                                                                                                     |
| ------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| RN-001 | O PhotoVault é um catalogador local-first; o catálogo não substitui nem incorpora os arquivos originais.                                                                                  |
| RN-002 | A importação registra referências e metadados; não move, renomeia, edita ou exclui arquivos de origem.                                                                                    |
| RN-003 | Miniaturas e caches são derivados regeneráveis e não são considerados arquivos originais.                                                                                                 |
| RN-004 | O usuário deve autorizar os diretórios que serão lidos durante importação e busca automática.                                                                                             |
| RN-005 | Um item é considerado ausente quando o caminho registrado não está acessível e nenhuma relocalização válida foi confirmada.                                                               |
| RN-006 | Ao detectar um arquivo ausente, o PhotoVault deve tentar localizá-lo automaticamente apenas nos locais autorizados pelo usuário.                                                          |
| RN-007 | Nome, extensão, tamanho e metadados podem ajudar a encontrar candidatos, mas não comprovam por si só a identidade do arquivo.                                                             |
| RN-008 | A relocalização automática só pode atualizar a referência após validar a identidade do conteúdo por SHA-256. Em caso de ambiguidade ou falha de validação, não atualizar automaticamente. |
| RN-009 | Se a busca automática falhar, o item permanece no catálogo como ausente e o usuário pode indicar manualmente o arquivo correto.                                                           |
| RN-010 | O SHA-256 do conteúdo é o critério de identificação de duplicidade; nome e caminho não definem duplicidade.                                                                               |
| RN-011 | Identificar duplicados nunca autoriza exclusão automática. Qualquer ação futura sobre originais exigiria confirmação explícita e especificação própria.                                   |
| RN-012 | Álbuns são coleções organizacionais virtuais; adicionar ou remover itens de um álbum não altera os arquivos originais.                                                                    |
| RN-013 | O usuário pode solicitar a cópia/exportação dos arquivos de um álbum para uma pasta física escolhida. A cópia é uma operação explícita e não altera nem remove os originais.              |
| RN-014 | Conflitos de nome, falhas de permissão ou falta de espaço durante exportação devem ser informados; o sistema não deve sobrescrever silenciosamente arquivos existentes.                   |
| RN-015 | HDs externos, pendrives e outros volumes removíveis não fazem parte do escopo suportado do MVP; o suporte será avaliado em versão futura.                                                 |
| RN-016 | A primeira versão terá como plataformas oficialmente suportadas Windows 10 e Windows 11.                                                                                                  |
| RN-017 | O PhotoVault deve operar offline para as funcionalidades essenciais do MVP.                                                                                                               |
| RN-018 | Nenhuma mídia ou metadado será enviado a serviço externo sem uma funcionalidade futura específica, consentimento explícito e documentação própria.                                        |
| RN-019 | Operações demoradas, como hashing, indexação, busca de arquivos movidos e exportação, não devem bloquear a interface.                                                                     |
| RN-020 | Erros em um arquivo individual não devem interromper desnecessariamente o processamento dos demais arquivos de um lote.                                                                   |

## Observações de implementação

- A busca automática deve ter escopo controlado: diretórios autorizados e limites configuráveis para evitar varreduras inesperadas em todo o disco.
- SHA-256 pode ser custoso para arquivos grandes. A implementação pode usar tamanho como pré-filtro, mas o hash integral permanece como validação final.
- Caso o conteúdo tenha mudado, o hash será diferente; o sistema não deve tratar o arquivo alterado como a mesma mídia sem uma regra adicional aprovada.
- A exportação deve definir política clara para colisões de nomes antes da implementação (por exemplo, solicitar ação ou gerar nome alternativo), sem sobrescrita silenciosa.
