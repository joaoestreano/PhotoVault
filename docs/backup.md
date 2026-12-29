# Backup e restauração (PV-029)

## Formato `.pvbackup`

Arquivo único com três partes:

1. linha de magia `PHOTOVAULT-BACKUP-1`;
2. manifesto JSON (`formatVersion`, `createdAt`, `schemaVersion`,
   `databaseBytes`, `sha256`);
3. snapshot SQLite consistente do catálogo, gerado com `VACUUM INTO`.

A exportação valida o snapshot isolado (`PRAGMA integrity_check`,
tabelas esperadas e versão de schema) antes de empacotar, grava em
arquivo temporário e renomeia para o destino escolhido no seletor
nativo.

## Restauração

1. A interface pede confirmação explícita, mostrando que o catálogo
   atual será substituído.
2. O backend confere magia, manifesto, tamanho e SHA-256; abre o banco
   do backup e valida integridade, tabelas e versão de schema (backup
   de versão mais nova do app é recusado).
3. Antes da troca, grava um backup de segurança do estado atual em
   `backups/pre-restore-<instante>.pvbackup` no diretório de dados.
4. A troca roda numa transação sobre a conexão viva; em caso de erro,
   rollback e o catálogo atual permanece. Backup antigo recebe as
   migrations novas logo após restaurar.

## Limitações

- O backup guarda o **catálogo**, não as fotos/vídeos originais nem o
  cache de miniaturas (miniaturas são regeneradas).
- Restaurar em outro computador exige os arquivos nos mesmos
  caminhos; os que não existirem aparecem como ausentes e podem ser
  reindexados.
- Não há criptografia: quem tiver o `.pvbackup` pode ler os caminhos e
  metadados do catálogo. Guarde o arquivo em local seguro.
- O backup de segurança pré-restauração fica no diretório de dados do
  app e não é apagado automaticamente.
