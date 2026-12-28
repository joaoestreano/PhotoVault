//! Acesso ao sistema de arquivos: importação (PV-014) e indexação
//! de diretórios (PV-015).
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

/// Resultado de uma varredura de diretório (PV-015).
#[derive(Debug, Default)]
pub struct ScanResult {
    /// Arquivos suportados encontrados, em ordem estável.
    pub files: Vec<PathBuf>,
    /// Diretórios/arquivos inacessíveis durante a varredura.
    pub errors: Vec<ImportError>,
}

/// Percorre recursivamente um diretório autorizado, coletando os
/// arquivos suportados. Diretórios inacessíveis viram erro no
/// resultado e a varredura continua nos demais. Links simbólicos de
/// diretório não são seguidos (evita ciclos).
pub fn scan_directory(root: &Path) -> ScanResult {
    let mut result = ScanResult::default();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(error) => {
                result.errors.push(ImportError {
                    path: dir.to_string_lossy().to_string(),
                    message: format!("diretório inacessível: {error}"),
                });
                continue;
            }
        };
        let mut subdirs = Vec::new();
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => {
                    result.errors.push(ImportError {
                        path: dir.to_string_lossy().to_string(),
                        message: format!("entrada inacessível: {error}"),
                    });
                    continue;
                }
            };
            let path = entry.path();
            match entry.file_type() {
                Ok(file_type) if file_type.is_dir() => subdirs.push(path),
                Ok(file_type) if file_type.is_file() => {
                    if media_type_for_path(&path).is_some() {
                        result.files.push(path);
                    }
                }
                Ok(_) => {}
                Err(error) => result.errors.push(ImportError {
                    path: path.to_string_lossy().to_string(),
                    message: format!("arquivo inacessível: {error}"),
                }),
            }
        }
        subdirs.sort();
        stack.extend(subdirs.into_iter().rev());
    }
    result.files.sort();
    result
}

/// Indexa um diretório autorizado (PV-015): varre recursivamente,
/// registra os metadados básicos (caminho, nome, tipo, tamanho,
/// instante) e evita duplicados pelo caminho já catalogado.
pub fn index_directory(database: &Database, root: &Path) -> ImportSummary {
    if !root.is_dir() {
        return ImportSummary {
            imported: 0,
            already_cataloged: 0,
            errors: vec![ImportError {
                path: root.to_string_lossy().to_string(),
                message: "diretório não encontrado ou inacessível".to_string(),
            }],
        };
    }
    let scan = scan_directory(root);
    let paths: Vec<String> = scan
        .files
        .iter()
        .map(|path| path.to_string_lossy().to_string())
        .collect();
    let mut summary = import_paths(database, &paths);
    summary.errors.extend(scan.errors);
    summary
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

    #[test]
    fn index_directory_recurses_and_dedupes() {
        let root =
            std::env::temp_dir().join(format!("photovault-pv015-test-{}", std::process::id()));
        let nested = root.join("viagem").join("dia1");
        std::fs::create_dir_all(&nested).expect("criar pastas");
        std::fs::write(root.join("a.jpg"), b"a").expect("a.jpg");
        std::fs::write(nested.join("b.mp4"), b"bb").expect("b.mp4");
        std::fs::write(nested.join("leiame.txt"), b"txt").expect("txt");

        let database = Database::open_in_memory().expect("banco");
        let summary = index_directory(&database, &root);
        assert_eq!(summary.imported, 2);
        assert_eq!(summary.errors.len(), 0);

        let again = index_directory(&database, &root);
        assert_eq!(again.imported, 0);
        assert_eq!(again.already_cataloged, 2);

        let missing = index_directory(&database, &root.join("nao-existe"));
        assert_eq!(missing.imported, 0);
        assert_eq!(missing.errors.len(), 1);

        let _ = std::fs::remove_dir_all(&root);
    }
}
