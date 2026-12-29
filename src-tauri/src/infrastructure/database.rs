//! Conexão SQLite, configuração e migrations versionadas (PV-010).
//!
//! Toda conexão aberta por aqui recebe `PRAGMA foreign_keys = ON` e
//! `journal_mode = WAL`, conforme o modelo da PV-009. As migrations são
//! embutidas no binário, aplicadas em ordem, cada uma em sua transação, e
//! registradas em `schema_migrations`; abrir um banco já migrado é um
//! no-op.

use std::path::Path;
use std::sync::Mutex;

use rusqlite::Connection;

use crate::domain::{PersistenceError, PersistenceResult};

/// Migrations em ordem de aplicação: (versão, SQL).
const MIGRATIONS: &[(i64, &str)] = &[
    (1, include_str!("../../migrations/0001_initial.sql")),
    (
        2,
        include_str!("../../migrations/0002_watched_directory.sql"),
    ),
    (3, include_str!("../../migrations/0003_camera_metadata.sql")),
    (
        4,
        include_str!("../../migrations/0004_performance_indexes.sql"),
    ),
];

/// Banco local do PhotoVault: uma conexão SQLite protegida por mutex,
/// compartilhada pelos repositórios.
pub struct Database {
    pub(crate) connection: Mutex<Connection>,
}

impl Database {
    /// Abre (criando se preciso) o banco no caminho dado, configura a
    /// conexão e aplica as migrations pendentes.
    pub fn open(path: &Path) -> PersistenceResult<Self> {
        let connection = Connection::open(path).map_err(infrastructure_error)?;
        Self::from_connection(connection)
    }

    /// Banco em memória, para testes. WAL não se aplica a `:memory:`,
    /// mas `foreign_keys` e as migrations são as mesmas.
    pub fn open_in_memory() -> PersistenceResult<Self> {
        let connection = Connection::open_in_memory().map_err(infrastructure_error)?;
        Self::from_connection(connection)
    }

    fn from_connection(connection: Connection) -> PersistenceResult<Self> {
        configure(&connection)?;
        migrate(&connection)?;
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    /// Versão de schema aplicada (maior migration registrada).
    pub fn schema_version(&self) -> PersistenceResult<i64> {
        let connection = self.lock()?;
        connection
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
                [],
                |row| row.get(0),
            )
            .map_err(infrastructure_error)
    }

    pub(crate) fn lock(&self) -> PersistenceResult<std::sync::MutexGuard<'_, Connection>> {
        self.connection
            .lock()
            .map_err(|_| PersistenceError::Infrastructure("conexão envenenada".to_string()))
    }
}

fn configure(connection: &Connection) -> PersistenceResult<()> {
    connection
        .execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA busy_timeout = 5000;
             PRAGMA cache_size = -16000;
             PRAGMA temp_store = MEMORY;
             PRAGMA mmap_size = 67108864;",
        )
        .map_err(infrastructure_error)
}

pub(crate) fn migrate(connection: &Connection) -> PersistenceResult<()> {
    migrate_inner(connection, false)
}

/// Migrations dentro de uma transação já aberta (restauração de
/// backup): usa SAVEPOINT por migration para o rollback externo
/// desfazer também a atualização de schema.
pub(crate) fn migrate_in_transaction(connection: &Connection) -> PersistenceResult<()> {
    migrate_inner(connection, true)
}

fn migrate_inner(connection: &Connection, in_transaction: bool) -> PersistenceResult<()> {
    connection
        .execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_migrations (
                 version    INTEGER PRIMARY KEY,
                 applied_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
             );",
        )
        .map_err(infrastructure_error)?;

    for (version, sql) in MIGRATIONS {
        let applied: bool = connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = ?1)",
                [version],
                |row| row.get(0),
            )
            .map_err(infrastructure_error)?;
        if applied {
            continue;
        }
        if in_transaction {
            let savepoint = format!("photovault_migration_{version}");
            connection
                .execute_batch(&format!("SAVEPOINT {savepoint};"))
                .map_err(infrastructure_error)?;
            let applied = connection
                .execute_batch(sql)
                .and_then(|()| {
                    connection.execute(
                        "INSERT INTO schema_migrations (version) VALUES (?1)",
                        [version],
                    )
                })
                .map_err(infrastructure_error);
            match applied {
                Ok(_) => connection
                    .execute_batch(&format!("RELEASE {savepoint};"))
                    .map_err(infrastructure_error)?,
                Err(error) => {
                    let _ = connection
                        .execute_batch(&format!("ROLLBACK TO {savepoint}; RELEASE {savepoint};"));
                    return Err(error);
                }
            }
        } else {
            let transaction = connection
                .unchecked_transaction()
                .map_err(infrastructure_error)?;
            transaction
                .execute_batch(sql)
                .map_err(infrastructure_error)?;
            transaction
                .execute(
                    "INSERT INTO schema_migrations (version) VALUES (?1)",
                    [version],
                )
                .map_err(infrastructure_error)?;
            transaction.commit().map_err(infrastructure_error)?;
        }
    }
    Ok(())
}

pub(crate) fn infrastructure_error(error: rusqlite::Error) -> PersistenceError {
    PersistenceError::Infrastructure(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrations_create_all_tables_and_are_idempotent() {
        let database = Database::open_in_memory().expect("abrir banco em memória");
        assert_eq!(database.schema_version().expect("versão"), 4);

        let connection = database.lock().expect("lock");
        let tables: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name IN \
                 ('media','album','album_media','tag','media_tag','favorite','collection','settings')",
                [],
                |row| row.get(0),
            )
            .expect("contar tabelas");
        assert_eq!(tables, 8);
        drop(connection);

        // Reabrir/migrar de novo não reaplica nem falha.
        let connection = database.lock().expect("lock");
        migrate(&connection).expect("migration idempotente");
    }

    #[test]
    fn foreign_keys_are_enforced() {
        let database = Database::open_in_memory().expect("abrir banco em memória");
        let connection = database.lock().expect("lock");
        let foreign_keys: i64 = connection
            .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
            .expect("pragma foreign_keys");
        assert_eq!(foreign_keys, 1);

        let result = connection.execute(
            "INSERT INTO favorite (media_id, favorited_at) VALUES (999, '2026-12-22T00:00:00Z')",
            [],
        );
        assert!(result.is_err(), "FK deveria rejeitar media inexistente");
    }

    #[test]
    fn file_database_uses_wal() {
        let path =
            std::env::temp_dir().join(format!("photovault-pv010-test-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let database = Database::open(&path).expect("abrir banco em arquivo");
        let connection = database.lock().expect("lock");
        let journal_mode: String = connection
            .query_row("PRAGMA journal_mode", [], |row| row.get(0))
            .expect("pragma journal_mode");
        assert_eq!(journal_mode.to_lowercase(), "wal");
        drop(connection);
        drop(database);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("db-wal"));
        let _ = std::fs::remove_file(path.with_extension("db-shm"));
    }
}
