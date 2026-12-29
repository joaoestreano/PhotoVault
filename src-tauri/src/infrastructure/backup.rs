//! Backup e restauração do catálogo (PV-029).
//!
//! Formato `.pvbackup` (arquivo único):
//! linha 1: magia `PHOTOVAULT-BACKUP-1`;
//! linha 2: manifesto JSON (versão do formato, instante, versão de
//! schema, tamanho e SHA-256 do banco);
//! restante: bytes de um snapshot SQLite consistente (`VACUUM INTO`).
//!
//! O backup guarda o **catálogo** (registros, álbuns, tags, favoritos,
//! pastas monitoradas e configurações). Ele não copia fotos/vídeos
//! originais nem o cache de miniaturas: restaurar em outro computador
//! exige que os arquivos existam nos mesmos caminhos, senão ficam
//! marcados como ausentes na próxima sincronização.

use std::io::Write;
use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::application::catalog::now_iso;

use super::access;
use super::database::{Database, migrate_in_transaction};
use super::hash::sha256_hex;

pub const BACKUP_MAGIC: &str = "PHOTOVAULT-BACKUP-1";
pub const BACKUP_EXTENSION: &str = "pvbackup";
/// Maior versão de schema que esta versão do app sabe restaurar.
pub const MAX_SCHEMA_VERSION: i64 = 4;
/// Teto do arquivo `.pvbackup` aceito na restauração (512 MiB):
/// catálogo legítimo é muito menor; acima disso é recusado antes de
/// ler o arquivo inteiro para a memória.
pub const MAX_BACKUP_BYTES: u64 = 512 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupInfo {
    pub path: String,
    pub created_at: String,
    pub schema_version: i64,
    pub database_bytes: i64,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreInfo {
    pub backup: BackupInfo,
    pub safety_backup_path: String,
}

fn validate_destination(path: &Path) -> Result<PathBuf, String> {
    let normalized =
        access::normalize_absolute(path).ok_or_else(|| "destino de backup inválido".to_string())?;
    if normalized
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case(BACKUP_EXTENSION))
        != Some(true)
    {
        return Err("o backup deve ter a extensão .pvbackup".to_string());
    }
    let parent = normalized
        .parent()
        .ok_or_else(|| "destino de backup inválido".to_string())?;
    access::canonical_directory(parent)?;
    Ok(normalized)
}

fn foreign_keys_ok(connection: &Connection) -> bool {
    // PRAGMA foreign_key_check devolve uma linha por violação.
    let Ok(mut statement) = connection.prepare("PRAGMA foreign_key_check") else {
        return false;
    };
    match statement.query([]) {
        Ok(mut rows) => matches!(rows.next(), Ok(None)),
        Err(_) => false,
    }
}

fn integrity_ok(connection: &Connection) -> bool {
    connection
        .query_row("PRAGMA integrity_check", [], |row| row.get::<_, String>(0))
        .map(|result| result == "ok")
        .unwrap_or(false)
}

fn schema_version(connection: &Connection) -> Result<i64, String> {
    connection
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |row| row.get(0),
        )
        .map_err(|_| "o arquivo não é um catálogo do PhotoVault".to_string())
}

fn validate_catalog(connection: &Connection) -> Result<i64, String> {
    if !integrity_ok(connection) {
        return Err("o backup está corrompido (integridade do banco)".to_string());
    }
    if !foreign_keys_ok(connection) {
        return Err("o backup está corrompido (referências inválidas)".to_string());
    }
    for table in ["media", "album", "tag", "favorite", "schema_migrations"] {
        let exists: bool = connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1)",
                [table],
                |row| row.get(0),
            )
            .unwrap_or(false);
        if !exists {
            return Err("o arquivo não é um catálogo do PhotoVault".to_string());
        }
    }
    let version = schema_version(connection)?;
    if version < 1 {
        return Err("o arquivo não é um catálogo do PhotoVault".to_string());
    }
    if version > MAX_SCHEMA_VERSION {
        return Err("este backup foi criado por uma versão mais nova do PhotoVault".to_string());
    }
    Ok(version)
}

/// Exporta um snapshot consistente do catálogo para `destination`.
pub fn export_backup(database: &Database, destination: &Path) -> Result<BackupInfo, String> {
    let destination = validate_destination(destination)?;
    let parent = destination.parent().expect("destino validado");
    let snapshot = parent.join(format!(
        ".photovault-snapshot-{}-{}.db",
        std::process::id(),
        now_iso().replace([':', '-'], "")
    ));
    let _ = std::fs::remove_file(&snapshot);

    let version = {
        let connection = database
            .lock()
            .map_err(|_| "não foi possível acessar o catálogo".to_string())?;
        let version = validate_catalog(&connection)?;
        connection
            .execute("VACUUM INTO ?1", [snapshot.to_string_lossy().to_string()])
            .map_err(|_| "não foi possível gerar o snapshot do catálogo".to_string())?;
        version
    };

    let result = (|| {
        let bytes = std::fs::read(&snapshot)
            .map_err(|_| "não foi possível ler o snapshot do catálogo".to_string())?;
        // Confere o snapshot isolado antes de empacotar.
        let check = Connection::open(&snapshot)
            .map_err(|_| "não foi possível validar o snapshot".to_string())?;
        validate_catalog(&check)?;
        drop(check);

        let created_at = now_iso();
        let sha256 = sha256_hex(&bytes);
        let manifest = serde_json::json!({
            "formatVersion": 1,
            "createdAt": created_at,
            "schemaVersion": version,
            "databaseBytes": bytes.len(),
            "sha256": sha256,
        });
        let temporary = parent.join(format!(
            ".photovault-backup-{}-{}.tmp",
            std::process::id(),
            created_at.replace([':', '-'], "")
        ));
        {
            let mut file = std::fs::File::create(&temporary)
                .map_err(|_| "não foi possível gravar o backup".to_string())?;
            writeln!(file, "{BACKUP_MAGIC}")
                .and_then(|_| writeln!(file, "{manifest}"))
                .and_then(|_| file.write_all(&bytes))
                .map_err(|_| "não foi possível gravar o backup".to_string())?;
            file.sync_all()
                .map_err(|_| "não foi possível concluir o backup".to_string())?;
        }
        std::fs::rename(&temporary, &destination)
            .map_err(|_| "não foi possível concluir o backup".to_string())?;
        Ok(BackupInfo {
            path: destination.to_string_lossy().to_string(),
            created_at,
            schema_version: version,
            database_bytes: bytes.len() as i64,
            sha256,
        })
    })();
    let _ = std::fs::remove_file(&snapshot);
    result
}

struct ParsedBackup {
    info: BackupInfo,
    database_bytes: Vec<u8>,
}

fn parse_backup(path: &Path) -> Result<ParsedBackup, String> {
    let canonical = access::canonical_file(path)?;
    if canonical
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case(BACKUP_EXTENSION))
        != Some(true)
    {
        return Err("escolha um arquivo .pvbackup".to_string());
    }
    let size = std::fs::metadata(&canonical)
        .map(|meta| meta.len())
        .map_err(|_| "não foi possível ler o backup".to_string())?;
    if size > MAX_BACKUP_BYTES {
        return Err("o backup excede o tamanho máximo aceito (512 MiB)".to_string());
    }
    let contents =
        std::fs::read(&canonical).map_err(|_| "não foi possível ler o backup".to_string())?;
    let mut lines = contents.splitn(3, |byte| *byte == b'\n');
    let magic = lines.next().unwrap_or_default();
    if magic != BACKUP_MAGIC.as_bytes() {
        return Err("o arquivo não é um backup do PhotoVault".to_string());
    }
    let manifest_line = lines
        .next()
        .ok_or_else(|| "backup incompleto".to_string())?;
    let database_bytes = lines
        .next()
        .ok_or_else(|| "backup incompleto".to_string())?
        .to_vec();
    let manifest: serde_json::Value = serde_json::from_slice(manifest_line)
        .map_err(|_| "manifesto do backup inválido".to_string())?;
    if manifest["formatVersion"].as_i64() != Some(1) {
        return Err("versão de backup não suportada".to_string());
    }
    let expected_bytes = manifest["databaseBytes"].as_i64().unwrap_or(-1);
    if expected_bytes != database_bytes.len() as i64 {
        return Err("o backup está truncado ou corrompido".to_string());
    }
    let sha256 = manifest["sha256"]
        .as_str()
        .ok_or_else(|| "manifesto do backup inválido".to_string())?
        .to_string();
    if sha256_hex(&database_bytes) != sha256 {
        return Err("o backup está corrompido (SHA-256 não confere)".to_string());
    }
    Ok(ParsedBackup {
        info: BackupInfo {
            path: canonical.to_string_lossy().to_string(),
            created_at: manifest["createdAt"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
            schema_version: manifest["schemaVersion"].as_i64().unwrap_or(0),
            database_bytes: expected_bytes,
            sha256,
        },
        database_bytes,
    })
}

fn quote_identifier(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// Restaura o catálogo de `backup_path`, gravando antes um backup de
/// segurança do estado atual em `safety_dir`. A troca de conteúdo roda
/// numa transação sobre a conexão viva; se algo falhar, o catálogo
/// atual permanece.
pub fn restore_backup(
    database: &Database,
    backup_path: &Path,
    safety_dir: &Path,
) -> Result<RestoreInfo, String> {
    let parsed = parse_backup(backup_path)?;
    std::fs::create_dir_all(safety_dir)
        .map_err(|_| "não foi possível preparar a restauração".to_string())?;
    let safety_path = safety_dir.join(format!(
        "pre-restore-{}.{}",
        now_iso().replace([':', '-'], ""),
        BACKUP_EXTENSION
    ));
    let safety = export_backup(database, &safety_path)?;

    let restored_db = safety_dir.join(format!(".photovault-restore-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&restored_db);
    std::fs::write(&restored_db, &parsed.database_bytes)
        .map_err(|_| "não foi possível preparar a restauração".to_string())?;

    let result = (|| {
        {
            let check = Connection::open(&restored_db)
                .map_err(|_| "não foi possível abrir o backup".to_string())?;
            let version = validate_catalog(&check)?;
            if version != parsed.info.schema_version {
                return Err("o manifesto do backup não confere com o banco".to_string());
            }
        }

        let connection = database
            .lock()
            .map_err(|_| "não foi possível acessar o catálogo".to_string())?;
        connection
            .execute_batch("PRAGMA foreign_keys = OFF;")
            .map_err(|_| "não foi possível preparar a restauração".to_string())?;
        let attach = connection.execute(
            "ATTACH DATABASE ?1 AS restored",
            [restored_db.to_string_lossy().to_string()],
        );
        if attach.is_err() {
            let _ = connection.execute_batch("PRAGMA foreign_keys = ON;");
            return Err("não foi possível abrir o backup".to_string());
        }

        // Cópia, integridade, referências e migrations na MESMA
        // transação: qualquer falha faz rollback e o catálogo atual
        // permanece intacto (o backup de segurança é só uma cópia
        // extra, não o mecanismo de rollback).
        let restore_result = (|| {
            connection
                .execute_batch("BEGIN IMMEDIATE;")
                .map_err(|_| "não foi possível restaurar o catálogo".to_string())?;
            let inner = (|| {
                copy_restored_tables(&connection)?;
                if !integrity_ok(&connection) || !foreign_keys_ok(&connection) {
                    return Err(
                        "a restauração falhou na verificação de integridade; o catálogo atual foi mantido"
                            .to_string(),
                    );
                }
                // Backup antigo ganha as migrations novas na hora,
                // ainda dentro da transação.
                migrate_in_transaction(&connection)
                    .map_err(|_| "não foi possível atualizar o catálogo restaurado".to_string())?;
                if !integrity_ok(&connection) || !foreign_keys_ok(&connection) {
                    return Err(
                        "a restauração falhou na verificação final; o catálogo atual foi mantido"
                            .to_string(),
                    );
                }
                Ok::<(), String>(())
            })();
            match inner {
                Ok(()) => connection
                    .execute_batch("COMMIT;")
                    .map_err(|_| "não foi possível concluir a restauração".to_string()),
                Err(error) => {
                    let _ = connection.execute_batch("ROLLBACK;");
                    Err(error)
                }
            }
        })();
        let _ = connection.execute_batch("DETACH DATABASE restored;");
        let _ = connection.execute_batch("PRAGMA foreign_keys = ON;");
        restore_result?;
        Ok(RestoreInfo {
            backup: parsed.info.clone(),
            safety_backup_path: safety.path.clone(),
        })
    })();
    let _ = std::fs::remove_file(&restored_db);
    result
}

/// Copia tabelas/índices do banco anexado. Pressupõe transação já
/// aberta pelo chamador; não faz BEGIN/COMMIT próprios.
fn copy_restored_tables(connection: &Connection) -> Result<(), String> {
    let fail = |_: rusqlite::Error| "não foi possível restaurar o catálogo".to_string();
    let objects = |schema: &str, kind: &str| -> Result<Vec<(String, Option<String>)>, String> {
        let mut statement = connection
            .prepare(&format!(
                "SELECT name, sql FROM {schema}.sqlite_master \
                 WHERE type = ?1 AND name NOT LIKE 'sqlite_%' ORDER BY name"
            ))
            .map_err(fail)?;
        let rows = statement
            .query_map([kind], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
            })
            .map_err(fail)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(fail)
    };

    let restored_tables = objects("restored", "table")?;
    let restored_indexes = objects("restored", "index")?;

    for kind in ["view", "trigger", "index", "table"] {
        for (name, _) in objects("main", kind)? {
            connection
                .execute_batch(&format!(
                    "DROP {kind} IF EXISTS {};",
                    quote_identifier(&name)
                ))
                .map_err(fail)?;
        }
    }
    for (_, sql) in &restored_tables {
        if let Some(sql) = sql {
            connection.execute_batch(sql).map_err(fail)?;
        }
    }
    for (name, _) in &restored_tables {
        connection
            .execute_batch(&format!(
                "INSERT INTO {0} SELECT * FROM restored.{0};",
                quote_identifier(name)
            ))
            .map_err(fail)?;
    }
    for (_, sql) in &restored_indexes {
        if let Some(sql) = sql {
            connection.execute_batch(sql).map_err(fail)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{MediaRepository, NewMedia};
    use crate::infrastructure::repositories::SqliteMediaRepository;

    fn catalog_with_photo(path: &Path, photo_path: &str) -> Database {
        let database = Database::open(path).expect("banco");
        SqliteMediaRepository::new(&database)
            .insert(&NewMedia {
                path: photo_path.to_string(),
                file_name: "praia.jpg".to_string(),
                media_type: crate::domain::MediaType::Photo,
                file_size: 3,
                width: None,
                height: None,
                duration_ms: None,
                taken_at: None,
                imported_at: "2026-12-29T00:00:00Z".to_string(),
                hash: None,
                thumbnail_path: None,
                camera_make: None,
                camera_model: None,
            })
            .expect("catalogar");
        database
    }

    #[test]
    fn export_and_restore_round_trip_with_safety_backup() {
        let dir = std::env::temp_dir().join(format!("photovault-pv029-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("pasta");

        let source = catalog_with_photo(&dir.join("origem.db"), "/fotos/praia.jpg");
        let backup_path = dir.join("catalogo.pvbackup");
        let info = export_backup(&source, &backup_path).expect("exportar");
        assert_eq!(info.schema_version, MAX_SCHEMA_VERSION);
        assert!(info.database_bytes > 0);
        assert_eq!(info.sha256.len(), 64);
        drop(source);

        // Catálogo de destino com outro conteúdo: restauração substitui.
        let target = catalog_with_photo(&dir.join("destino.db"), "/fotos/outra.jpg");
        let restored =
            restore_backup(&target, &backup_path, &dir.join("backups")).expect("restaurar");
        assert!(Path::new(&restored.safety_backup_path).is_file());
        let media = SqliteMediaRepository::new(&target)
            .list()
            .expect("listar restaurado");
        assert_eq!(media.len(), 1);
        assert_eq!(media[0].path, "/fotos/praia.jpg");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn backup_with_broken_reference_is_rejected_and_catalog_kept() {
        let dir = std::env::temp_dir().join(format!("photovault-pv029-fk-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("pasta");
        let source = catalog_with_photo(&dir.join("origem.db"), "/fotos/praia.jpg");
        let backup_path = dir.join("catalogo.pvbackup");
        export_backup(&source, &backup_path).expect("exportar");
        drop(source);
        // Adultera o snapshot dentro do backup mantendo manifesto e
        // SHA coerentes: favorito apontando para mídia inexistente.
        let parsed = parse_backup(&backup_path).expect("parse");
        let snapshot = dir.join("adulterado.db");
        std::fs::write(&snapshot, &parsed.database_bytes).expect("snapshot");
        {
            let connection = Connection::open(&snapshot).expect("abrir snapshot");
            connection
                .execute_batch(
                    "PRAGMA foreign_keys = OFF; \
                     INSERT INTO favorite (media_id, favorited_at) \
                     VALUES (999, '2026-12-29T00:00:00Z');",
                )
                .expect("adulterar");
        }
        let bytes = std::fs::read(&snapshot).expect("ler snapshot");
        let manifest = serde_json::json!({
            "formatVersion": 1,
            "createdAt": parsed.info.created_at,
            "schemaVersion": parsed.info.schema_version,
            "databaseBytes": bytes.len(),
            "sha256": sha256_hex(&bytes),
        });
        let mut forged = format!("{BACKUP_MAGIC}\n{manifest}\n").into_bytes();
        forged.extend_from_slice(&bytes);
        std::fs::write(&backup_path, forged).expect("forjar backup");

        let target = catalog_with_photo(&dir.join("destino.db"), "/fotos/outra.jpg");
        assert!(restore_backup(&target, &backup_path, &dir.join("backups")).is_err());
        let media = SqliteMediaRepository::new(&target).list().expect("listar");
        assert_eq!(media.len(), 1);
        assert_eq!(media[0].path, "/fotos/outra.jpg", "catálogo atual intacto");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_or_foreign_backup_is_rejected() {
        let dir =
            std::env::temp_dir().join(format!("photovault-pv029-erro-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("pasta");
        let database = catalog_with_photo(&dir.join("catalogo.db"), "/fotos/praia.jpg");
        let backup_path = dir.join("catalogo.pvbackup");
        export_backup(&database, &backup_path).expect("exportar");

        let mut contents = std::fs::read(&backup_path).expect("ler");
        let last = contents.len() - 1;
        contents[last] ^= 0xff;
        std::fs::write(&backup_path, contents).expect("corromper");
        assert!(restore_backup(&database, &backup_path, &dir.join("backups")).is_err());

        let foreign = dir.join("outro.pvbackup");
        std::fs::write(&foreign, b"nao e backup").expect("estrangeiro");
        assert!(restore_backup(&database, &foreign, &dir.join("backups")).is_err());
        assert!(export_backup(&database, &dir.join("sem-extensao.db")).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
