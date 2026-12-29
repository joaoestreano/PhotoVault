//! Camada de apresentação do backend: comandos Tauri registrados.
//!
//! Cada comando valida seus argumentos e delega a lógica a um caso de uso
//! da camada de aplicação. Nenhuma regra de negócio vive aqui.
//!
//! Limites de dependência: pode depender de `application` e `domain`;
//! nunca acessa `infrastructure` diretamente nem expõe tipos internos
//! ao frontend sem um contrato explícito.

use std::sync::Arc;

use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::domain::{Media, MediaRepository, MediaType};
use crate::infrastructure::database::Database;
use crate::infrastructure::repositories::SqliteMediaRepository;

/// Contrato de mídia exposto ao frontend (PV-013). Espelha a entidade
/// do domínio sem vazar tipos internos.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaDto {
    pub id: i64,
    pub path: String,
    pub file_name: String,
    pub media_type: String,
    pub file_size: i64,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub duration_ms: Option<i64>,
    pub taken_at: Option<String>,
    pub imported_at: String,
    pub hash: Option<String>,
    pub missing_at: Option<String>,
    pub camera_make: Option<String>,
    pub camera_model: Option<String>,
}

impl From<Media> for MediaDto {
    fn from(media: Media) -> Self {
        Self {
            id: media.id,
            path: media.path,
            file_name: media.file_name,
            media_type: match media.media_type {
                MediaType::Photo => "photo".to_string(),
                MediaType::Video => "video".to_string(),
            },
            file_size: media.file_size,
            width: media.width,
            height: media.height,
            duration_ms: media.duration_ms,
            taken_at: media.taken_at,
            imported_at: media.imported_at,
            hash: media.hash,
            missing_at: media.missing_at,
            camera_make: media.camera_make,
            camera_model: media.camera_model,
        }
    }
}

/// Lista as mídias catalogadas para a galeria (PV-013).
#[tauri::command]
pub fn list_media(database: State<'_, Arc<Database>>) -> Result<Vec<MediaDto>, String> {
    let repository = SqliteMediaRepository::new(&database);
    let media = repository.list().map_err(|error| error.to_string())?;
    Ok(media.into_iter().map(MediaDto::from).collect())
}

/// Resultado de importação exposto ao frontend (PV-014).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportSummaryDto {
    pub imported: usize,
    pub already_cataloged: usize,
    pub marked_missing: usize,
    pub errors: Vec<ImportErrorDto>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportErrorDto {
    pub path: String,
    pub message: String,
}

impl From<crate::domain::ImportSummary> for ImportSummaryDto {
    fn from(summary: crate::domain::ImportSummary) -> Self {
        Self {
            imported: summary.imported,
            already_cataloged: summary.already_cataloged,
            marked_missing: summary.marked_missing,
            errors: summary
                .errors
                .into_iter()
                .map(|error| ImportErrorDto {
                    path: error.path,
                    message: error.message,
                })
                .collect(),
        }
    }
}

/// Importa arquivos escolhidos pelo usuário (PV-014). Valida extensão
/// e existência no backend; erros voltam por arquivo.
#[tauri::command]
pub fn import_files(database: State<'_, Arc<Database>>, paths: Vec<String>) -> ImportSummaryDto {
    crate::infrastructure::files::import_paths(&database, &paths).into()
}

/// Indexa um diretório autorizado (PV-015), recursivamente.
#[tauri::command]
pub fn index_directory(database: State<'_, Arc<Database>>, path: String) -> ImportSummaryDto {
    crate::infrastructure::files::index_directory(&database, std::path::Path::new(&path)).into()
}

/// Diretório monitorado exposto ao frontend (PV-016).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchedDirectoryDto {
    pub id: i64,
    pub path: String,
    pub created_at: String,
    pub last_scanned_at: Option<String>,
}

impl From<crate::domain::WatchedDirectory> for WatchedDirectoryDto {
    fn from(directory: crate::domain::WatchedDirectory) -> Self {
        Self {
            id: directory.id,
            path: directory.path,
            created_at: directory.created_at,
            last_scanned_at: directory.last_scanned_at,
        }
    }
}

#[tauri::command]
pub fn list_watched_directories(
    database: State<'_, Arc<Database>>,
) -> Result<Vec<WatchedDirectoryDto>, String> {
    use crate::domain::WatchedDirectoryRepository;
    let repository =
        crate::infrastructure::repositories::SqliteWatchedDirectoryRepository::new(&database);
    Ok(repository
        .list()
        .map_err(|error| error.to_string())?
        .into_iter()
        .map(WatchedDirectoryDto::from)
        .collect())
}

/// Registra um diretório para monitoramento e já sincroniza (PV-016).
#[tauri::command]
pub fn add_watched_directory(
    database: State<'_, Arc<Database>>,
    path: String,
) -> Result<ImportSummaryDto, String> {
    use crate::domain::WatchedDirectoryRepository;
    if !std::path::Path::new(&path).is_dir() {
        return Err("diretório não encontrado ou inacessível".to_string());
    }
    let repository =
        crate::infrastructure::repositories::SqliteWatchedDirectoryRepository::new(&database);
    let directory = repository
        .add(&path, &crate::application::catalog::now_iso())
        .map_err(|error| error.to_string())?;
    Ok(crate::infrastructure::files::sync_watched_directory(&database, &directory).into())
}

#[tauri::command]
pub fn remove_watched_directory(database: State<'_, Arc<Database>>, id: i64) -> Result<(), String> {
    use crate::domain::WatchedDirectoryRepository;
    crate::infrastructure::repositories::SqliteWatchedDirectoryRepository::new(&database)
        .remove(id)
        .map_err(|error| error.to_string())
}

/// Sincroniza agora todos os diretórios monitorados (PV-016).
#[tauri::command]
pub fn sync_watched_directories(database: State<'_, Arc<Database>>) -> ImportSummaryDto {
    use crate::domain::WatchedDirectoryRepository;
    let directories =
        crate::infrastructure::repositories::SqliteWatchedDirectoryRepository::new(&database)
            .list()
            .unwrap_or_default();
    let mut total = crate::domain::ImportSummary::default();
    for directory in &directories {
        let summary = crate::infrastructure::files::sync_watched_directory(&database, directory);
        total.imported += summary.imported;
        total.already_cataloged += summary.already_cataloged;
        total.marked_missing += summary.marked_missing;
        total.errors.extend(summary.errors);
    }
    total.into()
}

/// Grupo de duplicados exposto ao frontend (PV-017).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateGroupDto {
    pub hash: String,
    pub media: Vec<MediaDto>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicatesDto {
    pub groups: Vec<DuplicateGroupDto>,
    pub errors: Vec<ImportErrorDto>,
}

/// Calcula hashes pendentes e agrupa duplicados (PV-017).
#[tauri::command]
pub fn find_duplicates(database: State<'_, Arc<Database>>) -> DuplicatesDto {
    let (groups, errors) = crate::infrastructure::files::find_duplicates(&database);
    DuplicatesDto {
        groups: groups
            .into_iter()
            .map(|group| DuplicateGroupDto {
                hash: group.hash,
                media: group.media.into_iter().map(MediaDto::from).collect(),
            })
            .collect(),
        errors: errors
            .into_iter()
            .map(|error| ImportErrorDto {
                path: error.path,
                message: error.message,
            })
            .collect(),
    }
}

/// Relê metadados EXIF de todo o catálogo (PV-018).
#[tauri::command]
pub fn refresh_metadata(database: State<'_, Arc<Database>>) -> ImportSummaryDto {
    crate::infrastructure::files::refresh_metadata(&database).into()
}

/// Diretórios do app conhecidos pelo backend (PV-019): o frontend
/// nunca monta caminhos de cache por conta própria.
#[derive(Debug, Clone)]
pub struct AppPaths {
    pub data_dir: std::path::PathBuf,
}

impl AppPaths {
    pub fn thumbnails_dir(&self) -> std::path::PathBuf {
        self.data_dir.join("thumbnails")
    }
}

/// Garante e devolve a miniatura em cache da mídia (PV-019).
/// `None` = vídeo/ausente: a galeria mantém o placeholder. A geração
/// roda fora da thread da interface.
#[tauri::command]
pub async fn get_thumbnail(
    app: AppHandle,
    database: State<'_, Arc<Database>>,
    paths: State<'_, AppPaths>,
    media_id: i64,
) -> Result<Option<String>, String> {
    let database = database.inner().clone();
    let cache_dir = paths.thumbnails_dir();
    let thumbnail = tauri::async_runtime::spawn_blocking(move || {
        crate::infrastructure::thumbnails::ensure_thumbnail(&database, &cache_dir, media_id)
    })
    .await
    .map_err(|_| "falha ao gerar a miniatura".to_string())??;
    if let Some(path) = &thumbnail {
        // Escopo do asset protocol: só este arquivo de cache (PV-019;
        // revisão completa de acesso é a PV-026).
        let _ = app.asset_protocol_scope().allow_file(path);
    }
    Ok(thumbnail.map(|path| path.to_string_lossy().to_string()))
}
