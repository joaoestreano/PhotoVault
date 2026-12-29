//! Camada de infraestrutura: implementações concretas.
//!
//! Repositórios SQLite, acesso ao sistema de arquivos, leitura de
//! metadados, geração de thumbnails e logging vivem aqui, implementando
//! as interfaces definidas pelo domínio.
//!
//! Limites de dependência: pode depender de `domain` (para implementar
//! suas interfaces); não é acessada diretamente por `commands`.
//!
//! Persistência local (PV-010): [`database`] cuida da conexão SQLite
//! (foreign_keys, WAL), das migrations versionadas e da inicialização;
//! [`repositories`] implementa os repositórios do domínio.

pub mod access;
pub mod backup;
pub mod database;
pub mod exif;
pub mod files;
pub mod hash;
pub mod logging;
pub mod repositories;
pub mod thumbnails;
pub mod watcher;
