# Requisitos Não Funcionais

**Versão:** 1.1 — decisões aprovadas em 02/12/2026

| ID      | Requisito               | Descrição / validação                                                                                      |
| ------- | ----------------------- | ---------------------------------------------------------------------------------------------------------- |
| RNF-001 | Privacidade local       | Catálogo e metadados permanecem no dispositivo; validar ausência de transmissão não solicitada             |
| RNF-002 | Segurança de arquivos   | Operações de catalogação são somente leitura sobre originais; cópia de exportação é explícita              |
| RNF-003 | Integridade             | SHA-256 calculado sobre conteúdo; testar arquivos idênticos em caminhos diferentes                         |
| RNF-004 | Confiabilidade          | Falhas de leitura, hash, miniatura ou cópia devem ser registradas e apresentadas sem corromper o catálogo  |
| RNF-005 | Desempenho              | Indexação e hashing devem ocorrer sem bloquear a interface; medir em conjuntos representativos             |
| RNF-006 | Usabilidade             | Estados de indexação, ausência, relocalização e exportação devem ser compreensíveis                        |
| RNF-007 | Manutenibilidade        | Separação Presentation, Application, Domain e Infrastructure                                               |
| RNF-008 | Testabilidade           | Vitest no frontend e testes Rust no backend; cobrir regras críticas                                        |
| RNF-009 | Portabilidade de dados  | Backup/restauração documentados e testados                                                                 |
| RNF-010 | Operação offline        | Funcionalidades essenciais não dependem de serviços remotos                                                |
| RNF-011 | Compatibilidade         | Validar instalação, execução e testes no Windows 10 e Windows 11                                           |
| RNF-012 | Não destrutividade      | Nenhum fluxo de importação, indexação, relocalização ou organização remove ou altera originais             |
| RNF-013 | Exportação segura       | Cópia para pasta física deve tratar colisões, permissões, falta de espaço e interrupções                   |
| RNF-014 | Dispositivos removíveis | Suporte dedicado a HDs externos e pendrives não é requisito do MVP; deve ser reavaliado para versão futura |

## Diretrizes de validação

- Testar permissões negadas, caminhos inválidos, arquivos bloqueados e arquivos removidos durante a indexação.
- Testar relocalização com arquivo renomeado, movido, cópia idêntica, arquivo de mesmo nome com conteúdo diferente e múltiplos candidatos idênticos.
- Testar exportação com nome duplicado no destino, destino sem permissão, espaço insuficiente e cancelamento/interrupção.
- Validar que nenhuma operação de catalogação altera data/conteúdo dos originais.
- Executar pipeline de CI em ambiente Windows para os alvos da primeira versão.
