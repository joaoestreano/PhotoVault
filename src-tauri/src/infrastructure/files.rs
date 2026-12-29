//! Acesso ao sistema de arquivos: importação (PV-014), indexação
//! (PV-015) e sincronização de diretórios monitorados (PV-016).
//!
//! Importar é catalogar: o arquivo original nunca é movido, renomeado
//! ou alterado. Cada arquivo é validado (existência, ser arquivo,
//! extensão suportada) e registrado no catálogo; erros são coletados
//! por arquivo sem interromper os demais.

use std::path::{Path, PathBuf};

use crate::application::catalog::{media_type_for_path, now_iso};
use crate::domain::{ImportError, ImportSummary, MediaRepository, NewMedia};

use super::access;
use super::database::Database;
use super::repositories::SqliteMediaRepository;

/// Importa os arquivos dos caminhos dados para o catálogo.
pub fn import_paths(database: &Database, paths: &[String]) -> ImportSummary {
    let repository = SqliteMediaRepository::new(database);
    let mut summary = ImportSummary::default();
    if paths.len() > access::MAX_IMPORT_PATHS {
        summary.errors.push(ImportError {
            path: String::new(),
            message: format!(
                "importação limitada a {} arquivos por vez",
                access::MAX_IMPORT_PATHS
            ),
        });
        return summary;
    }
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
    // PV-026: canonicaliza (resolve `..` e links) e confirma arquivo
    // regular antes de catalogar; a extensão é conferida no caminho
    // real, não só no nome apresentado.
    let canonical = access::canonical_file(path)?;
    let metadata = std::fs::metadata(&canonical)
        .map_err(|_| "arquivo não encontrado ou inacessível".to_string())?;
    let media_type =
        media_type_for_path(&canonical).ok_or_else(|| "extensão não suportada".to_string())?;
    let absolute = absolute_path(path);
    let path_string = absolute.to_string_lossy().to_string();

    if let Some(existing) = repository
        .get_by_path(&path_string)
        .map_err(|_| "não foi possível registrar no catálogo".to_string())?
    {
        if existing.missing_at.is_some() {
            repository
                .clear_missing(existing.id)
                .map_err(|_| "não foi possível registrar no catálogo".to_string())?;
        }
        return Ok(false);
    }

    let file_name = absolute
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| path_string.clone());
    // Metadados EXIF/dimensões (PV-018); sem EXIF, campos vazios.
    let image = super::exif::read_image_metadata(&absolute);
    repository
        .insert(&NewMedia {
            path: path_string,
            file_name,
            media_type,
            file_size: metadata.len() as i64,
            width: image.width,
            height: image.height,
            duration_ms: None,
            taken_at: image.taken_at,
            imported_at: now_iso(),
            hash: None,
            thumbnail_path: None,
            camera_make: image.camera_make,
            camera_model: image.camera_model,
        })
        .map_err(|_| "não foi possível registrar no catálogo".to_string())?;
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
    // A canonicalização valida o escopo (PV-026), mas os caminhos
    // devolvidos ficam sob a raiz como o usuário a escolheu: no Windows
    // o caminho canonicalizado ganha o prefixo `\\?\`, que quebraria a
    // comparação com o catálogo e poluiria a interface.
    let display_root = absolute_path(root);
    let root = match access::canonical_directory(root) {
        Ok(root) => root,
        Err(message) => {
            result.errors.push(ImportError {
                path: root.to_string_lossy().to_string(),
                message,
            });
            return result;
        }
    };
    let mut stack = vec![root.clone()];
    while let Some(dir) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(_error) => {
                result.errors.push(ImportError {
                    path: dir.to_string_lossy().to_string(),
                    message: "diretório inacessível".to_string(),
                });
                continue;
            }
        };
        let mut subdirs = Vec::new();
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(_error) => {
                    result.errors.push(ImportError {
                        path: dir.to_string_lossy().to_string(),
                        message: "entrada inacessível".to_string(),
                    });
                    continue;
                }
            };
            let path = entry.path();
            match entry.file_type() {
                Ok(file_type) if file_type.is_dir() => {
                    // PV-026: subdiretório só entra se continuar dentro
                    // da raiz autorizada (links não são seguidos: o
                    // file_type de link não é dir nem file aqui).
                    if access::is_within(&path, &root) {
                        subdirs.push(path);
                    }
                }
                Ok(file_type) if file_type.is_file() => {
                    if media_type_for_path(&path).is_some() && access::is_within(&path, &root) {
                        let relative = path.strip_prefix(&root).unwrap_or(&path);
                        result.files.push(display_root.join(relative));
                    }
                }
                Ok(_) => {}
                Err(_error) => result.errors.push(ImportError {
                    path: path.to_string_lossy().to_string(),
                    message: "arquivo inacessível".to_string(),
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
    if let Err(message) = access::canonical_directory(root) {
        return ImportSummary {
            errors: vec![ImportError {
                path: root.to_string_lossy().to_string(),
                message,
            }],
            ..ImportSummary::default()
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

/// Sincroniza um diretório monitorado (PV-016): importa arquivos
/// novos, limpa a marca de ausente dos que voltaram e marca como
/// ausentes (sem apagar o registro) os catalogados sob o diretório
/// que sumiram do disco. Alterações durante a varredura aparecem como
/// erro ou são reconciliadas na próxima sincronização — nunca geram
/// registro duplicado, pois a chave é o caminho.
pub fn sync_watched_directory(
    database: &Database,
    directory: &crate::domain::WatchedDirectory,
) -> ImportSummary {
    let root = Path::new(&directory.path);
    if access::canonical_directory(root).is_err() {
        return ImportSummary {
            errors: vec![ImportError {
                path: directory.path.clone(),
                message: "diretório monitorado inacessível".to_string(),
            }],
            ..ImportSummary::default()
        };
    }
    let scan = scan_directory(root);
    let found: std::collections::HashSet<String> = scan
        .files
        .iter()
        .map(|path| absolute_path(path).to_string_lossy().to_string())
        .collect();
    let paths: Vec<String> = found.iter().cloned().collect();
    let mut summary = import_paths(database, &paths);
    summary.errors.extend(scan.errors);

    let repository = SqliteMediaRepository::new(database);
    if let Ok(cataloged) = repository.list() {
        let now = now_iso();
        for media in cataloged {
            let under_root = Path::new(&media.path).starts_with(root);
            if under_root
                && !found.contains(&media.path)
                && media.missing_at.is_none()
                && repository.mark_missing(media.id, &now).is_ok()
            {
                summary.marked_missing += 1;
            }
        }
    }

    use crate::domain::WatchedDirectoryRepository;
    let _ = super::repositories::SqliteWatchedDirectoryRepository::new(database)
        .mark_scanned(directory.id, &now_iso());
    summary
}

/// Sincroniza todos os diretórios monitorados. Devolve `true` se o
/// catálogo mudou (importações ou ausências novas).
pub fn sync_all_watched(database: &Database) -> bool {
    use crate::domain::WatchedDirectoryRepository;
    let directories = super::repositories::SqliteWatchedDirectoryRepository::new(database)
        .list()
        .unwrap_or_default();
    let mut changed = false;
    for directory in &directories {
        let summary = sync_watched_directory(database, directory);
        if summary.imported > 0 || summary.marked_missing > 0 {
            changed = true;
        }
    }
    changed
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

    #[test]
    fn sync_detects_new_and_removed_files() {
        use crate::domain::WatchedDirectoryRepository;

        let root =
            std::env::temp_dir().join(format!("photovault-pv016-test-{}", std::process::id()));
        std::fs::create_dir_all(&root).expect("criar pasta");
        std::fs::write(root.join("um.jpg"), b"1").expect("um.jpg");

        let database = Database::open_in_memory().expect("banco");
        let watched = super::super::repositories::SqliteWatchedDirectoryRepository::new(&database)
            .add(&root.to_string_lossy(), &now_iso())
            .expect("registrar diretório");

        let first = sync_watched_directory(&database, &watched);
        assert_eq!(first.imported, 1);
        assert_eq!(first.marked_missing, 0);

        // Novo arquivo aparece; o antigo some do disco.
        std::fs::write(root.join("dois.jpg"), b"2").expect("dois.jpg");
        std::fs::remove_file(root.join("um.jpg")).expect("remover um.jpg");
        let second = sync_watched_directory(&database, &watched);
        assert_eq!(second.imported, 1);
        assert_eq!(second.marked_missing, 1);

        let repository = SqliteMediaRepository::new(&database);
        let media = repository.list().expect("listar");
        assert_eq!(media.len(), 2, "registro ausente é preservado");
        assert_eq!(
            media
                .iter()
                .filter(|item| item.missing_at.is_some())
                .count(),
            1
        );

        // Arquivo volta: marca de ausente é limpa.
        std::fs::write(root.join("um.jpg"), b"1").expect("um.jpg de volta");
        let third = sync_watched_directory(&database, &watched);
        assert_eq!(third.imported, 0);
        assert_eq!(third.marked_missing, 0);
        assert!(
            repository
                .list()
                .expect("listar")
                .iter()
                .all(|item| item.missing_at.is_none())
        );

        let _ = std::fs::remove_dir_all(&root);
    }
}

/// Calcula e persiste o SHA-256 das mídias ainda sem hash e devolve
/// os grupos de duplicados (PV-017).
/// Arquivo inacessível vira erro no resumo e não bloqueia os demais;
/// identificar duplicados nunca apaga nem altera originais (RN-011).
pub fn find_duplicates(
    database: &Database,
) -> (Vec<crate::domain::DuplicateGroup>, Vec<ImportError>) {
    let repository = SqliteMediaRepository::new(database);
    let mut errors = Vec::new();
    let cataloged = repository.list().unwrap_or_default();
    for media in &cataloged {
        if media.hash.is_some() || media.missing_at.is_some() {
            continue;
        }
        match super::hash::sha256_file_hex(Path::new(&media.path)) {
            Ok(hash) => {
                if let Err(_error) = repository.update_hash(media.id, &hash) {
                    errors.push(ImportError {
                        path: media.path.clone(),
                        message: "não foi possível atualizar o catálogo".to_string(),
                    });
                }
            }
            Err(_error) => errors.push(ImportError {
                path: media.path.clone(),
                message: "não foi possível ler o arquivo".to_string(),
            }),
        }
    }
    let refreshed = repository.list().unwrap_or_default();
    (crate::domain::group_duplicates(refreshed), errors)
}

#[cfg(test)]
mod duplicates_tests {
    use super::*;

    #[test]
    fn duplicates_group_identical_content() {
        let dir =
            std::env::temp_dir().join(format!("photovault-pv017-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("criar pasta");
        std::fs::write(dir.join("a.jpg"), b"mesmo-conteudo").expect("a");
        std::fs::write(dir.join("b.jpg"), b"mesmo-conteudo").expect("b");
        std::fs::write(dir.join("c.jpg"), b"outro").expect("c");

        let database = Database::open_in_memory().expect("banco");
        let summary = index_directory(&database, &dir);
        assert_eq!(summary.imported, 3);

        let (groups, errors) = find_duplicates(&database);
        assert_eq!(errors.len(), 0);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].media.len(), 2);
        assert_eq!(groups[0].hash.len(), 64);

        // Hash persistido: segunda chamada não recalcula nem muda grupos.
        let (again, _) = find_duplicates(&database);
        assert_eq!(again.len(), 1);

        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// Relê metadados EXIF/dimensões de todo o catálogo presente e
/// persiste (PV-018). `imported` conta registros atualizados.
pub fn refresh_metadata(database: &Database) -> ImportSummary {
    let repository = SqliteMediaRepository::new(database);
    let mut summary = ImportSummary::default();
    for media in repository.list().unwrap_or_default() {
        if media.missing_at.is_some() {
            continue;
        }
        if !Path::new(&media.path).is_file() {
            summary.errors.push(ImportError {
                path: media.path.clone(),
                message: "arquivo não encontrado ou inacessível".to_string(),
            });
            continue;
        }
        let image = super::exif::read_image_metadata(Path::new(&media.path));
        match repository.update_metadata(
            media.id,
            image.width,
            image.height,
            image.taken_at.as_deref(),
            image.camera_make.as_deref(),
            image.camera_model.as_deref(),
        ) {
            Ok(()) => summary.imported += 1,
            Err(_error) => summary.errors.push(ImportError {
                path: media.path.clone(),
                message: "não foi possível atualizar o catálogo".to_string(),
            }),
        }
    }
    summary
}
