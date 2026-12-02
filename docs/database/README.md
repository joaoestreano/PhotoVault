# Banco de dados

## Tecnologia
SQLite local.

## Objetivo
Persistir o catálogo e as configurações do PhotoVault. Os arquivos originais permanecem nos locais controlados pelo usuário; o banco guarda referências e metadados.

## Entidades candidatas

| Entidade | Responsabilidade |
|---|---|
| Media | Registro de uma imagem ou vídeo |
| Album | Agrupamento definido pelo usuário |
| Tag | Classificação atribuída pelo usuário |
| MediaTag | Associação N:N entre mídia e tag |
| Favorite | Estado de favorito, caso não seja atributo direto de Media |
| Collection | Coleção lógica, se houver distinção necessária em relação a Album |
| Settings | Preferências da aplicação |

## Pontos ainda a decidir
- Se `Favorite` será tabela própria ou atributo em `Media`.
- Diferença funcional entre `Album` e `Collection`.
- Estratégia de identificação de arquivos e duplicados.
- Campos EXIF e metadados específicos de vídeo.
- Política de migração e versionamento do schema.
- Estratégia de backup e restauração.

## Diretrizes
- Usar migrations versionadas.
- Definir chaves primárias e índices com base nas consultas reais.
- Armazenar datas em formato consistente, preferencialmente UTC.
- Tratar caminhos como referências que podem ficar indisponíveis.
- Não armazenar conteúdo binário original no banco sem decisão arquitetural explícita.
