//! Acesso ao sistema de arquivos para importação (PV-014).
//!
//! Importar é catalogar: o arquivo original nunca é movido, renomeado
//! ou alterado. Cada arquivo é validado (existência, ser arquivo,
//! extensão suportada) e registrado no catálogo; erros são coletados
//! por arquivo sem interromper os demais.

use std::path::{Path, PathBuf};

use crate::application::catalog::{media_type_for_path, now_iso};
use crate::domain::{ImportError, ImportSummary, MediaRepository, NewMedia};

use super::database::Database;
use super::repositories::SqliteMediaRepository;

/// Importa os arquivos dos caminhos dados para o catálogo.
pub fn import_paths(database: &Database, paths: &[String]) -> ImportSummary {
    let repository = SqliteMediaRepository::new(database);
    let mut summary = ImportSummary::default();
    for raw_path in paths {
        match import_one(&repository, Path::new(raw_path)) {
            Ok(true) => summary.imported += 1,
            Ok(false) => summary.already_cataloged += 1,
            Err(message) => summary.errors.push(ImportError {
                path: raw_path.clone(),
                message,
            }),
        }
    }
    summary
}

/// `Ok(true)` importou, `Ok(false)` já estava catalogado.
pub fn import_one(repository: &SqliteMediaRepository<'_>, path: &Path) -> Result<bool, String> {
    let metadata =
        std::fs::metadata(path).map_err(|_| "arquivo não encontrado ou inacessível".to_string())?;
    if !metadata.is_file() {
        return Err("o caminho não é um arquivo".to_string());
    }
    let media_type =
        media_type_for_path(path).ok_or_else(|| "extensão não suportada".to_string())?;
    let absolute = absolute_path(path);
    let path_string = absolute.to_string_lossy().to_string();

    if let Some(existing) = repository
        .get_by_path(&path_string)
        .map_err(|error| error.to_string())?
    {
        if existing.missing_at.is_some() {
            repository
                .clear_missing(existing.id)
                .map_err(|error| error.to_string())?;
        }
        return Ok(false);
    }

    let file_name = absolute
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| path_string.clone());
    repository
        .insert(&NewMedia {
            path: path_string,
            file_name,
            media_type,
            file_size: metadata.len() as i64,
            width: None,
            height: None,
            duration_ms: None,
            taken_at: None,
            imported_at: now_iso(),
            hash: None,
            thumbnail_path: None,
        })
        .map_err(|error| error.to_string())?;
    Ok(true)
}

/// Caminho absoluto sem canonicalizar (canonicalizar no Windows
/// prefixa `\\?\`, que poluiria o catálogo e a interface).
pub fn absolute_path(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|dir| dir.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn temp_file(name: &str, contents: &[u8]) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("photovault-pv014-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("criar diretório temporário");
        let path = dir.join(name);
        let mut file = std::fs::File::create(&path).expect("criar arquivo");
        file.write_all(contents).expect("escrever");
        path
    }

    #[test]
    fn import_validates_and_registers() {
        let database = Database::open_in_memory().expect("banco");
        let photo = temp_file("foto.jpg", b"fake-jpeg");
        let notes = temp_file("notas.txt", b"texto");
        let missing = std::env::temp_dir().join("photovault-nao-existe.jpg");

        let summary = import_paths(
            &database,
            &[
                photo.to_string_lossy().to_string(),
                notes.to_string_lossy().to_string(),
                missing.to_string_lossy().to_string(),
            ],
        );
        assert_eq!(summary.imported, 1);
        assert_eq!(summary.already_cataloged, 0);
        assert_eq!(summary.errors.len(), 2);

        // Reimportar o mesmo arquivo não duplica o registro.
        let again = import_paths(&database, &[photo.to_string_lossy().to_string()]);
        assert_eq!(again.imported, 0);
        assert_eq!(again.already_cataloged, 1);

        let repository = SqliteMediaRepository::new(&database);
        let media = repository.list().expect("listar");
        assert_eq!(media.len(), 1);
        assert_eq!(media[0].file_name, "foto.jpg");
        assert_eq!(media[0].file_size, 9);
    }
}
