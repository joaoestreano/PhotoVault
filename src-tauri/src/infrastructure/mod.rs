//! Camada de infraestrutura: implementações concretas.
//!
//! Repositórios SQLite, acesso ao sistema de arquivos, leitura de
//! metadados, geração de thumbnails e logging vivem aqui, implementando
//! as interfaces definidas pelo domínio.
//!
//! Limites de dependência: pode depender de `domain` (para implementar
//! suas interfaces); não é acessada diretamente por `commands`.
