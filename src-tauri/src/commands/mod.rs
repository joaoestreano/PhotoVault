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

/// Erro padronizado exposto ao frontend (PV-027): código estável para
/// diagnóstico e mensagem compreensível para o usuário. Detalhes
/// internos (SQL, caminhos, erro do SO) nunca atravessam esta fronteira;
/// vão para o log local com o código da operação.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppError {
    pub code: &'static str,
    pub message: String,
}

impl AppError {
    pub fn validation(message: impl Into<String>) -> Self {
        Self {
            code: "validation",
            message: message.into(),
        }
    }
    pub fn not_found(message: impl Into<String>) -> Self {
        Self {
            code: "not_found",
            message: message.into(),
        }
    }
    pub fn conflict(message: impl Into<String>) -> Self {
        Self {
            code: "conflict",
            message: message.into(),
        }
    }
    pub fn io(message: impl Into<String>) -> Self {
        Self {
            code: "io",
            message: message.into(),
        }
    }
    pub fn internal(operation: &'static str) -> Self {
        crate::infrastructure::logging::log_event(
            crate::infrastructure::logging::Level::Error,
            operation,
            "codigo=internal",
        );
        Self {
            code: "internal",
            message: "Algo não funcionou como esperado. Tente novamente.".to_string(),
        }
    }
}

impl From<crate::domain::PersistenceError> for AppError {
    fn from(error: crate::domain::PersistenceError) -> Self {
        match error {
            crate::domain::PersistenceError::NotFound => {
                Self::not_found("Registro não encontrado.")
            }
            crate::domain::PersistenceError::Infrastructure(detail) => {
                crate::infrastructure::logging::log_event(
                    crate::infrastructure::logging::Level::Error,
                    "persistence",
                    &format!("codigo=persistence detalhe={detail}"),
                );
                Self {
                    code: "persistence",
                    message: "Não foi possível acessar o catálogo local. Tente novamente."
                        .to_string(),
                }
            }
        }
    }
}

impl From<String> for AppError {
    fn from(message: String) -> Self {
        Self::validation(message)
    }
}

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
    pub tags: Vec<String>,
    pub is_favorite: bool,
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
            tags: media.tags,
            is_favorite: media.is_favorite,
        }
    }
}

/// Lista as mídias catalogadas para a galeria (PV-013).
#[tauri::command]
pub fn list_media(database: State<'_, Arc<Database>>) -> Result<Vec<MediaDto>, AppError> {
    let repository = SqliteMediaRepository::new(&database);
    let media = repository.list().map_err(AppError::from)?;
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
pub async fn import_files(
    database: State<'_, Arc<Database>>,
    paths: Vec<String>,
) -> ImportSummaryDto {
    // PV-028: trabalho pesado fora da thread da interface.
    let database = database.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::infrastructure::files::import_paths(&database, &paths).into()
    })
    .await
    .unwrap_or_else(|_| ImportSummaryDto {
        imported: 0,
        already_cataloged: 0,
        marked_missing: 0,
        errors: vec![ImportErrorDto {
            path: String::new(),
            message: "a importação foi interrompida".to_string(),
        }],
    })
}

/// Indexa um diretório autorizado (PV-015), recursivamente.
#[tauri::command]
pub async fn index_directory(database: State<'_, Arc<Database>>, path: String) -> ImportSummaryDto {
    let database = database.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::infrastructure::files::index_directory(&database, std::path::Path::new(&path)).into()
    })
    .await
    .unwrap_or_else(|_| ImportSummaryDto {
        imported: 0,
        already_cataloged: 0,
        marked_missing: 0,
        errors: vec![ImportErrorDto {
            path: String::new(),
            message: "a indexação foi interrompida".to_string(),
        }],
    })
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
) -> Result<Vec<WatchedDirectoryDto>, AppError> {
    use crate::domain::WatchedDirectoryRepository;
    let repository =
        crate::infrastructure::repositories::SqliteWatchedDirectoryRepository::new(&database);
    Ok(repository
        .list()
        .map_err(AppError::from)?
        .into_iter()
        .map(WatchedDirectoryDto::from)
        .collect())
}

/// Registra um diretório para monitoramento e já sincroniza (PV-016).
#[tauri::command]
pub async fn add_watched_directory(
    database: State<'_, Arc<Database>>,
    path: String,
) -> Result<ImportSummaryDto, AppError> {
    use crate::domain::WatchedDirectoryRepository;
    // PV-026: só diretório real, canonicalizado e fora da raiz do disco
    // pode virar escopo monitorado.
    crate::infrastructure::access::canonical_directory(std::path::Path::new(&path))?;
    let repository =
        crate::infrastructure::repositories::SqliteWatchedDirectoryRepository::new(&database);
    // Guarda o caminho como escolhido (sem o prefixo `\\?\` do Windows);
    // a validação de escopo canonicaliza a cada sincronização.
    let directory = repository
        .add(
            &crate::infrastructure::files::absolute_path(std::path::Path::new(&path))
                .to_string_lossy(),
            &crate::application::catalog::now_iso(),
        )
        .map_err(AppError::from)?;
    let database = database.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::infrastructure::files::sync_watched_directory(&database, &directory).into()
    })
    .await
    .map_err(|_| AppError::internal("add_watched_directory"))
}

#[tauri::command]
pub fn remove_watched_directory(
    database: State<'_, Arc<Database>>,
    id: i64,
) -> Result<(), AppError> {
    use crate::domain::WatchedDirectoryRepository;
    crate::infrastructure::repositories::SqliteWatchedDirectoryRepository::new(&database)
        .remove(id)
        .map_err(AppError::from)
}

/// Sincroniza agora todos os diretórios monitorados (PV-016).
#[tauri::command]
pub async fn sync_watched_directories(database: State<'_, Arc<Database>>) -> ImportSummaryDto {
    let database = database.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        use crate::domain::WatchedDirectoryRepository;
        let directories =
            crate::infrastructure::repositories::SqliteWatchedDirectoryRepository::new(&database)
                .list()
                .unwrap_or_default();
        let mut total = crate::domain::ImportSummary::default();
        for directory in &directories {
            let summary =
                crate::infrastructure::files::sync_watched_directory(&database, directory);
            total.imported += summary.imported;
            total.already_cataloged += summary.already_cataloged;
            total.marked_missing += summary.marked_missing;
            total.errors.extend(summary.errors);
        }
        ImportSummaryDto::from(total)
    })
    .await
    .unwrap_or_else(|_| ImportSummaryDto {
        imported: 0,
        already_cataloged: 0,
        marked_missing: 0,
        errors: vec![ImportErrorDto {
            path: String::new(),
            message: "a sincronização foi interrompida".to_string(),
        }],
    })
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
pub async fn find_duplicates(database: State<'_, Arc<Database>>) -> DuplicatesDto {
    let database = database.inner().clone();
    let (groups, errors) = tauri::async_runtime::spawn_blocking(move || {
        crate::infrastructure::files::find_duplicates(&database)
    })
    .await
    .unwrap_or_default();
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
pub async fn refresh_metadata(database: State<'_, Arc<Database>>) -> ImportSummaryDto {
    let database = database.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::infrastructure::files::refresh_metadata(&database).into()
    })
    .await
    .unwrap_or_else(|_| ImportSummaryDto {
        imported: 0,
        already_cataloged: 0,
        marked_missing: 0,
        errors: vec![ImportErrorDto {
            path: String::new(),
            message: "a atualização de metadados foi interrompida".to_string(),
        }],
    })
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
) -> Result<Option<String>, AppError> {
    let database = database.inner().clone();
    let cache_dir = paths.thumbnails_dir();
    let thumbnail = tauri::async_runtime::spawn_blocking(move || {
        crate::infrastructure::thumbnails::ensure_thumbnail(&database, &cache_dir, media_id)
    })
    .await
    .map_err(|_| AppError::internal("get_thumbnail"))?
    .map_err(AppError::io)?;
    if let Some(path) = &thumbnail {
        // PV-026: só libera no asset protocol se o arquivo estiver
        // comprovadamente dentro do cache de miniaturas do app.
        let cache_dir = paths.thumbnails_dir();
        if crate::infrastructure::access::is_within(path, &cache_dir) {
            let _ = app.asset_protocol_scope().allow_file(path);
        } else {
            return Err(AppError::validation("miniatura fora do cache autorizado"));
        }
    }
    Ok(thumbnail.map(|path| path.to_string_lossy().to_string()))
}

/// Álbum exposto ao frontend (PV-020).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AlbumDto {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub cover_media_id: Option<i64>,
    pub created_at: String,
    pub updated_at: String,
    pub media_count: i64,
}

impl From<crate::domain::Album> for AlbumDto {
    fn from(album: crate::domain::Album) -> Self {
        Self {
            id: album.id,
            name: album.name,
            description: album.description,
            cover_media_id: album.cover_media_id,
            created_at: album.created_at,
            updated_at: album.updated_at,
            media_count: album.media_count,
        }
    }
}

fn validate_album(
    name: &str,
    description: &Option<String>,
) -> Result<(String, Option<String>), AppError> {
    let name = name.trim().to_string();
    if name.is_empty() || name.chars().count() > 120 {
        return Err(AppError::validation(
            "o nome do álbum deve ter de 1 a 120 caracteres",
        ));
    }
    let description = description
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_string);
    if description
        .as_deref()
        .is_some_and(|text| text.chars().count() > 500)
    {
        return Err(AppError::validation(
            "a descrição deve ter no máximo 500 caracteres",
        ));
    }
    Ok((name, description))
}

fn album_error(error: crate::domain::PersistenceError) -> AppError {
    if error.to_string().contains("UNIQUE") {
        AppError::conflict("Já existe um álbum com esse nome.")
    } else {
        AppError::from(error)
    }
}

#[tauri::command]
pub fn list_albums(database: State<'_, Arc<Database>>) -> Result<Vec<AlbumDto>, AppError> {
    use crate::domain::AlbumRepository;
    Ok(
        crate::infrastructure::repositories::SqliteAlbumRepository::new(&database)
            .list()
            .map_err(album_error)?
            .into_iter()
            .map(AlbumDto::from)
            .collect(),
    )
}

#[tauri::command]
pub fn create_album(
    database: State<'_, Arc<Database>>,
    name: String,
    description: Option<String>,
) -> Result<AlbumDto, AppError> {
    use crate::domain::AlbumRepository;
    let (name, description) = validate_album(&name, &description)?;
    crate::infrastructure::repositories::SqliteAlbumRepository::new(&database)
        .create(
            &name,
            description.as_deref(),
            &crate::application::catalog::now_iso(),
        )
        .map(AlbumDto::from)
        .map_err(album_error)
}

#[tauri::command]
pub fn update_album(
    database: State<'_, Arc<Database>>,
    id: i64,
    name: String,
    description: Option<String>,
) -> Result<(), AppError> {
    use crate::domain::AlbumRepository;
    let (name, description) = validate_album(&name, &description)?;
    crate::infrastructure::repositories::SqliteAlbumRepository::new(&database)
        .update(
            id,
            &name,
            description.as_deref(),
            &crate::application::catalog::now_iso(),
        )
        .map_err(album_error)
}

#[tauri::command]
pub fn delete_album(database: State<'_, Arc<Database>>, id: i64) -> Result<(), AppError> {
    use crate::domain::AlbumRepository;
    crate::infrastructure::repositories::SqliteAlbumRepository::new(&database)
        .delete(id)
        .map_err(album_error)
}

#[tauri::command]
pub fn list_album_media(
    database: State<'_, Arc<Database>>,
    album_id: i64,
) -> Result<Vec<MediaDto>, AppError> {
    use crate::domain::AlbumRepository;
    Ok(
        crate::infrastructure::repositories::SqliteAlbumRepository::new(&database)
            .list_media(album_id)
            .map_err(album_error)?
            .into_iter()
            .map(MediaDto::from)
            .collect(),
    )
}

#[tauri::command]
pub fn add_media_to_album(
    database: State<'_, Arc<Database>>,
    album_id: i64,
    media_ids: Vec<i64>,
) -> Result<(), AppError> {
    use crate::domain::AlbumRepository;
    let repository = crate::infrastructure::repositories::SqliteAlbumRepository::new(&database);
    let now = crate::application::catalog::now_iso();
    for media_id in media_ids {
        repository
            .add_media(album_id, media_id, &now)
            .map_err(album_error)?;
    }
    Ok(())
}

#[tauri::command]
pub fn remove_media_from_album(
    database: State<'_, Arc<Database>>,
    album_id: i64,
    media_ids: Vec<i64>,
) -> Result<(), AppError> {
    use crate::domain::AlbumRepository;
    let repository = crate::infrastructure::repositories::SqliteAlbumRepository::new(&database);
    for media_id in media_ids {
        repository
            .remove_media(album_id, media_id)
            .map_err(album_error)?;
    }
    Ok(())
}

/// Tag exposta ao frontend (PV-021).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TagDto {
    pub id: i64,
    pub name: String,
    pub created_at: String,
    pub media_count: i64,
}

impl From<crate::domain::Tag> for TagDto {
    fn from(tag: crate::domain::Tag) -> Self {
        Self {
            id: tag.id,
            name: tag.name,
            created_at: tag.created_at,
            media_count: tag.media_count,
        }
    }
}

fn validate_tag_name(name: &str) -> Result<String, AppError> {
    let normalized = name.trim().to_lowercase();
    if normalized.is_empty() || normalized.chars().count() > 50 || normalized.contains(',') {
        return Err(AppError::validation(
            "a tag deve ter de 1 a 50 caracteres, sem vírgula",
        ));
    }
    Ok(normalized)
}

fn tag_error(error: crate::domain::PersistenceError) -> AppError {
    if error.to_string().contains("UNIQUE") {
        AppError::conflict("Já existe uma tag com esse nome.")
    } else {
        AppError::from(error)
    }
}

#[tauri::command]
pub fn list_tags(database: State<'_, Arc<Database>>) -> Result<Vec<TagDto>, AppError> {
    use crate::domain::TagRepository;
    Ok(
        crate::infrastructure::repositories::SqliteTagRepository::new(&database)
            .list()
            .map_err(tag_error)?
            .into_iter()
            .map(TagDto::from)
            .collect(),
    )
}

#[tauri::command]
pub fn create_tag(database: State<'_, Arc<Database>>, name: String) -> Result<TagDto, AppError> {
    use crate::domain::TagRepository;
    let name = validate_tag_name(&name)?;
    crate::infrastructure::repositories::SqliteTagRepository::new(&database)
        .create_or_get(&name, &crate::application::catalog::now_iso())
        .map(TagDto::from)
        .map_err(tag_error)
}

#[tauri::command]
pub fn rename_tag(
    database: State<'_, Arc<Database>>,
    id: i64,
    name: String,
) -> Result<(), AppError> {
    use crate::domain::TagRepository;
    let name = validate_tag_name(&name)?;
    crate::infrastructure::repositories::SqliteTagRepository::new(&database)
        .rename(id, &name)
        .map_err(tag_error)
}

#[tauri::command]
pub fn delete_tag(database: State<'_, Arc<Database>>, id: i64) -> Result<(), AppError> {
    use crate::domain::TagRepository;
    crate::infrastructure::repositories::SqliteTagRepository::new(&database)
        .delete(id)
        .map_err(tag_error)
}

/// Associa uma tag (criando se preciso) às mídias dadas (PV-021).
#[tauri::command]
pub fn tag_media(
    database: State<'_, Arc<Database>>,
    media_ids: Vec<i64>,
    name: String,
) -> Result<TagDto, AppError> {
    use crate::domain::TagRepository;
    let name = validate_tag_name(&name)?;
    let repository = crate::infrastructure::repositories::SqliteTagRepository::new(&database);
    let tag = repository
        .create_or_get(&name, &crate::application::catalog::now_iso())
        .map_err(tag_error)?;
    for media_id in media_ids {
        repository.tag_media(media_id, tag.id).map_err(tag_error)?;
    }
    Ok(tag.into())
}

#[tauri::command]
pub fn untag_media(
    database: State<'_, Arc<Database>>,
    media_id: i64,
    name: String,
) -> Result<(), AppError> {
    use crate::domain::TagRepository;
    let name = validate_tag_name(&name)?;
    let repository = crate::infrastructure::repositories::SqliteTagRepository::new(&database);
    if let Some(tag) = repository
        .list()
        .map_err(tag_error)?
        .into_iter()
        .find(|tag| tag.name == name)
    {
        repository
            .untag_media(media_id, tag.id)
            .map_err(tag_error)?;
    }
    Ok(())
}

#[tauri::command]
pub fn list_media_by_tag(
    database: State<'_, Arc<Database>>,
    tag_id: i64,
) -> Result<Vec<MediaDto>, AppError> {
    use crate::domain::TagRepository;
    Ok(
        crate::infrastructure::repositories::SqliteTagRepository::new(&database)
            .list_media(tag_id)
            .map_err(tag_error)?
            .into_iter()
            .map(MediaDto::from)
            .collect(),
    )
}

/// Marca/desmarca favorita (PV-022).
#[tauri::command]
pub fn set_favorite(
    database: State<'_, Arc<Database>>,
    media_id: i64,
    favorite: bool,
) -> Result<(), AppError> {
    use crate::domain::FavoriteRepository;
    let repository = crate::infrastructure::repositories::SqliteFavoriteRepository::new(&database);
    if favorite {
        repository
            .add(media_id, &crate::application::catalog::now_iso())
            .map_err(AppError::from)
    } else {
        repository.remove(media_id).map_err(AppError::from)
    }
}

/// Coleção de favoritos, mais recentes primeiro (PV-022).
#[tauri::command]
pub fn list_favorites(database: State<'_, Arc<Database>>) -> Result<Vec<MediaDto>, AppError> {
    use crate::domain::FavoriteRepository;
    Ok(
        crate::infrastructure::repositories::SqliteFavoriteRepository::new(&database)
            .list()
            .map_err(AppError::from)?
            .into_iter()
            .map(MediaDto::from)
            .collect(),
    )
}

/// Filtros de pesquisa vindos do frontend (PV-023).
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaFilterDto {
    pub query: Option<String>,
    pub media_type: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub tag: Option<String>,
    pub camera: Option<String>,
    pub favorites_only: bool,
    pub missing_only: bool,
}

/// Pesquisa com filtros combináveis (PV-023).
#[tauri::command]
pub fn search_media(
    database: State<'_, Arc<Database>>,
    filter: MediaFilterDto,
) -> Result<Vec<MediaDto>, AppError> {
    let media_type = match filter.media_type.as_deref() {
        None | Some("") => None,
        Some("photo") => Some(MediaType::Photo),
        Some("video") => Some(MediaType::Video),
        Some(_) => return Err(AppError::validation("tipo de mídia inválido")),
    };
    let valid_date = |value: &Option<String>| {
        value.as_deref().is_none_or(|date| {
            date.len() == 10
                && date.chars().enumerate().all(|(index, ch)| {
                    if index == 4 || index == 7 {
                        ch == '-'
                    } else {
                        ch.is_ascii_digit()
                    }
                })
        })
    };
    if !valid_date(&filter.date_from) || !valid_date(&filter.date_to) {
        return Err(AppError::validation("data inválida; use AAAA-MM-DD"));
    }
    let repository = SqliteMediaRepository::new(&database);
    Ok(repository
        .search(&media_filter(filter, media_type))
        .map_err(AppError::from)?
        .into_iter()
        .map(MediaDto::from)
        .collect())
}

fn media_filter(
    filter: MediaFilterDto,
    media_type: Option<MediaType>,
) -> crate::domain::MediaFilter {
    crate::domain::MediaFilter {
        query: filter.query,
        media_type,
        date_from: filter.date_from,
        date_to: filter.date_to,
        tag: filter.tag,
        camera: filter.camera,
        favorites_only: filter.favorites_only,
        missing_only: filter.missing_only,
    }
}

fn parse_filter(filter: MediaFilterDto) -> Result<crate::domain::MediaFilter, AppError> {
    let media_type = match filter.media_type.as_deref() {
        None | Some("") => None,
        Some("photo") => Some(MediaType::Photo),
        Some("video") => Some(MediaType::Video),
        Some(_) => return Err(AppError::validation("tipo de mídia inválido")),
    };
    let valid_date = |value: &Option<String>| {
        value.as_deref().is_none_or(|date| {
            date.len() == 10
                && date.chars().enumerate().all(|(index, ch)| {
                    if index == 4 || index == 7 {
                        ch == '-'
                    } else {
                        ch.is_ascii_digit()
                    }
                })
        })
    };
    if !valid_date(&filter.date_from) || !valid_date(&filter.date_to) {
        return Err(AppError::validation("data inválida; use AAAA-MM-DD"));
    }
    Ok(media_filter(filter, media_type))
}

/// Página de mídias exposta ao frontend (PV-028).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaPageDto {
    pub items: Vec<MediaDto>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
}

/// Busca paginada para a galeria carregar em lotes (PV-028).
#[tauri::command]
pub async fn search_media_page(
    database: State<'_, Arc<Database>>,
    filter: MediaFilterDto,
    limit: i64,
    offset: i64,
) -> Result<MediaPageDto, AppError> {
    let filter = parse_filter(filter)?;
    let database = database.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let page = SqliteMediaRepository::new(&database)
            .search_page(&filter, limit, offset)
            .map_err(AppError::from)?;
        Ok(MediaPageDto {
            items: page.items.into_iter().map(MediaDto::from).collect(),
            total: page.total,
            limit: page.limit,
            offset: page.offset,
        })
    })
    .await
    .map_err(|_| AppError::internal("search_media_page"))?
}

/// Autoriza a leitura de uma mídia catalogada pelo asset protocol e
/// devolve o caminho (PV-024/PV-025). Só mídias do catálogo podem ser
/// liberadas; caminho arbitrário do frontend nunca é aceito.
#[tauri::command]
pub fn authorize_media(
    app: AppHandle,
    database: State<'_, Arc<Database>>,
    media_id: i64,
) -> Result<String, AppError> {
    let media = SqliteMediaRepository::new(&database)
        .get_by_id(media_id)
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::not_found("Mídia não encontrada no catálogo."))?;
    if media.missing_at.is_some() {
        return Err(AppError::validation(
            "arquivo não encontrado ou inacessível",
        ));
    }
    // PV-026: canonicaliza o caminho catalogado e reconfere a extensão
    // suportada antes de liberar exatamente esse arquivo no asset
    // protocol. Nenhum diretório de mídia é liberado.
    let canonical =
        crate::infrastructure::access::canonical_file(std::path::Path::new(&media.path))?;
    if crate::application::catalog::media_type_for_path(&canonical).is_none() {
        return Err(AppError::validation("formato não suportado"));
    }
    app.asset_protocol_scope()
        .allow_file(&canonical)
        .map_err(|_| AppError::io("Não foi possível autorizar a leitura do arquivo."))?;
    Ok(canonical.to_string_lossy().to_string())
}

/// Backup exportado exposto ao frontend (PV-029).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInfoDto {
    pub path: String,
    pub created_at: String,
    pub schema_version: i64,
    pub database_bytes: i64,
    pub sha256: String,
}

impl From<crate::infrastructure::backup::BackupInfo> for BackupInfoDto {
    fn from(info: crate::infrastructure::backup::BackupInfo) -> Self {
        Self {
            path: info.path,
            created_at: info.created_at,
            schema_version: info.schema_version,
            database_bytes: info.database_bytes,
            sha256: info.sha256,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreInfoDto {
    pub backup: BackupInfoDto,
    pub safety_backup_path: String,
}

/// Exporta o catálogo para o destino escolhido no seletor nativo
/// (PV-029). O destino é validado no backend.
#[tauri::command]
pub async fn export_backup(
    database: State<'_, Arc<Database>>,
    path: String,
) -> Result<BackupInfoDto, AppError> {
    let database = database.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::infrastructure::backup::export_backup(&database, std::path::Path::new(&path))
            .map(BackupInfoDto::from)
            .map_err(AppError::io)
    })
    .await
    .map_err(|_| AppError::internal("export_backup"))?
}

/// Restaura o catálogo de um `.pvbackup` (PV-029). A interface pede
/// confirmação explícita antes; o backend grava um backup de segurança
/// do estado atual e só troca o conteúdo após validar integridade e
/// SHA-256 do arquivo.
#[tauri::command]
pub async fn restore_backup(
    database: State<'_, Arc<Database>>,
    paths: State<'_, AppPaths>,
    path: String,
) -> Result<RestoreInfoDto, AppError> {
    let database = database.inner().clone();
    let safety_dir = paths.data_dir.join("backups");
    tauri::async_runtime::spawn_blocking(move || {
        crate::infrastructure::backup::restore_backup(
            &database,
            std::path::Path::new(&path),
            &safety_dir,
        )
        .map(|info| RestoreInfoDto {
            backup: BackupInfoDto::from(info.backup),
            safety_backup_path: info.safety_backup_path,
        })
        .map_err(AppError::io)
    })
    .await
    .map_err(|_| AppError::internal("restore_backup"))?
}
