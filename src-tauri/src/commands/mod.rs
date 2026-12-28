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
use tauri::State;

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
