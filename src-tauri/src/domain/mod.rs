//! Camada de domínio: entidades, objetos de valor, regras e interfaces.
//!
//! Independente de tecnologia: nenhum tipo de Tauri, banco de dados ou
//! sistema de arquivos atravessa esta fronteira.
//!
//! Limites de dependência: não depende de nenhuma outra camada.
//! As demais camadas dependem dela, nunca o contrário.
//!
//! Entidades e interfaces de repositório da persistência local (PV-010),
//! sobre o modelo aprovado na PV-009: Album manual, Collection inteligente
//! com regra salva, Favorite em tabela própria e arquivo ausente marcado
//! com `missing_at`, sem apagar o registro.

use std::fmt;

/// Erro de persistência exposto pelo domínio, sem tipos de SQLite.
#[derive(Debug)]
pub enum PersistenceError {
    /// Falha da infraestrutura ao executar a operação.
    Infrastructure(String),
    /// Registro não encontrado.
    NotFound,
}

impl fmt::Display for PersistenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Infrastructure(message) => write!(f, "erro de persistência: {message}"),
            Self::NotFound => write!(f, "registro não encontrado"),
        }
    }
}

impl std::error::Error for PersistenceError {}

pub type PersistenceResult<T> = Result<T, PersistenceError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaType {
    Photo,
    Video,
}

impl MediaType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Photo => "photo",
            Self::Video => "video",
        }
    }
}

/// Foto/vídeo catalogado. O arquivo original permanece onde o usuário o
/// guarda; aqui ficam a referência (`path`) e os metadados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Media {
    pub id: i64,
    pub path: String,
    pub file_name: String,
    pub media_type: MediaType,
    pub file_size: i64,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub duration_ms: Option<i64>,
    pub taken_at: Option<String>,
    pub imported_at: String,
    pub hash: Option<String>,
    pub thumbnail_path: Option<String>,
    /// Fabricante/modelo da câmera do EXIF (PV-018), quando houver.
    pub camera_make: Option<String>,
    pub camera_model: Option<String>,
    /// Preenchido quando o arquivo some do disco; o registro é preservado.
    pub missing_at: Option<String>,
    /// Nomes das tags associadas (PV-021), ordenados.
    pub tags: Vec<String>,
    /// Marcada como favorita (PV-022, tabela própria da PV-009).
    pub is_favorite: bool,
}

/// Dados de uma mídia ainda sem `id`, para inserção.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewMedia {
    pub path: String,
    pub file_name: String,
    pub media_type: MediaType,
    pub file_size: i64,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub duration_ms: Option<i64>,
    pub taken_at: Option<String>,
    pub imported_at: String,
    pub hash: Option<String>,
    pub thumbnail_path: Option<String>,
    pub camera_make: Option<String>,
    pub camera_model: Option<String>,
}

/// Agrupamento manual montado pelo usuário.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Album {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub cover_media_id: Option<i64>,
    pub created_at: String,
    pub updated_at: String,
    /// Quantidade de mídias no álbum (PV-020), calculada na listagem.
    pub media_count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    pub id: i64,
    /// Nome normalizado em minúsculas pela aplicação.
    pub name: String,
    pub created_at: String,
    /// Quantidade de mídias com a tag (PV-021), calculada na listagem.
    pub media_count: i64,
}

/// Agrupamento inteligente: o conteúdo é derivado de `rule_json` a cada
/// consulta, sem tabela de ligação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Collection {
    pub id: i64,
    pub name: String,
    pub rule_json: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Filtros combináveis de pesquisa (PV-023). Todos os campos são
/// opcionais e combinam com AND.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MediaFilter {
    /// Texto no nome do arquivo ou no caminho.
    pub query: Option<String>,
    pub media_type: Option<MediaType>,
    /// Data inicial `AAAA-MM-DD` (captura, ou importação sem EXIF).
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub tag: Option<String>,
    /// Texto em fabricante/modelo da câmera.
    pub camera: Option<String>,
    pub favorites_only: bool,
    pub missing_only: bool,
}

/// Página de resultados de busca (PV-028): a galeria carrega em lotes
/// em vez de materializar o catálogo inteiro na interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaPage {
    pub items: Vec<Media>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
}

pub trait MediaRepository {
    fn insert(&self, media: &NewMedia) -> PersistenceResult<Media>;
    fn get_by_id(&self, id: i64) -> PersistenceResult<Option<Media>>;
    fn get_by_path(&self, path: &str) -> PersistenceResult<Option<Media>>;
    fn list(&self) -> PersistenceResult<Vec<Media>>;
    fn search(&self, filter: &MediaFilter) -> PersistenceResult<Vec<Media>>;
    fn search_page(
        &self,
        filter: &MediaFilter,
        limit: i64,
        offset: i64,
    ) -> PersistenceResult<MediaPage>;
    /// Marca o arquivo como ausente sem apagar o registro.
    fn mark_missing(&self, id: i64, missing_at: &str) -> PersistenceResult<()>;
    /// Persiste o SHA-256 do conteúdo (PV-017).
    fn update_hash(&self, id: i64, hash: &str) -> PersistenceResult<()>;
    /// Persiste metadados EXIF/dimensões (PV-018).
    fn update_metadata(
        &self,
        id: i64,
        width: Option<i64>,
        height: Option<i64>,
        taken_at: Option<&str>,
        camera_make: Option<&str>,
        camera_model: Option<&str>,
    ) -> PersistenceResult<()>;
    /// Persiste o caminho da miniatura em cache (PV-019).
    fn update_thumbnail_path(&self, id: i64, thumbnail_path: Option<&str>)
    -> PersistenceResult<()>;
    /// Limpa a marca de ausente quando o arquivo volta.
    fn clear_missing(&self, id: i64) -> PersistenceResult<()>;
    fn delete(&self, id: i64) -> PersistenceResult<()>;
}

pub trait AlbumRepository {
    fn create(&self, name: &str, description: Option<&str>, now: &str) -> PersistenceResult<Album>;
    fn list(&self) -> PersistenceResult<Vec<Album>>;
    fn update(
        &self,
        id: i64,
        name: &str,
        description: Option<&str>,
        now: &str,
    ) -> PersistenceResult<()>;
    /// Exclui o álbum e seus vínculos; as mídias permanecem no catálogo.
    fn delete(&self, id: i64) -> PersistenceResult<()>;
    fn add_media(&self, album_id: i64, media_id: i64, added_at: &str) -> PersistenceResult<()>;
    /// Lote transacional: tudo ou nada.
    fn add_media_batch(
        &self,
        album_id: i64,
        media_ids: &[i64],
        added_at: &str,
    ) -> PersistenceResult<()>;
    fn remove_media(&self, album_id: i64, media_id: i64) -> PersistenceResult<()>;
    fn remove_media_batch(&self, album_id: i64, media_ids: &[i64]) -> PersistenceResult<()>;
    fn list_media(&self, album_id: i64) -> PersistenceResult<Vec<Media>>;
}

pub trait TagRepository {
    /// Cria a tag (nome normalizado em minúsculas) ou devolve a existente.
    fn create_or_get(&self, name: &str, now: &str) -> PersistenceResult<Tag>;
    fn list(&self) -> PersistenceResult<Vec<Tag>>;
    fn rename(&self, id: i64, name: &str) -> PersistenceResult<()>;
    /// Exclui a tag e suas associações; as mídias permanecem.
    fn delete(&self, id: i64) -> PersistenceResult<()>;
    fn tag_media(&self, media_id: i64, tag_id: i64) -> PersistenceResult<()>;
    /// Cria/obtém a tag e associa o lote numa transação só.
    fn tag_media_batch(&self, name: &str, media_ids: &[i64], now: &str) -> PersistenceResult<Tag>;
    fn untag_media(&self, media_id: i64, tag_id: i64) -> PersistenceResult<()>;
    fn list_for_media(&self, media_id: i64) -> PersistenceResult<Vec<Tag>>;
    fn list_media(&self, tag_id: i64) -> PersistenceResult<Vec<Media>>;
}

pub trait FavoriteRepository {
    fn add(&self, media_id: i64, favorited_at: &str) -> PersistenceResult<()>;
    fn remove(&self, media_id: i64) -> PersistenceResult<()>;
    fn is_favorite(&self, media_id: i64) -> PersistenceResult<bool>;
    fn list(&self) -> PersistenceResult<Vec<Media>>;
}

pub trait CollectionRepository {
    fn create(&self, name: &str, rule_json: &str, now: &str) -> PersistenceResult<Collection>;
    fn list(&self) -> PersistenceResult<Vec<Collection>>;
}

pub trait SettingsRepository {
    fn get(&self, key: &str) -> PersistenceResult<Option<String>>;
    fn set(&self, key: &str, value: &str, now: &str) -> PersistenceResult<()>;
}

/// Erro de importação de um arquivo específico (PV-014). A importação
/// continua nos demais arquivos; nada é inventado nem apagado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportError {
    pub path: String,
    pub message: String,
}

/// Resultado de uma importação/indexação (PV-014/PV-015).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportSummary {
    pub imported: usize,
    pub already_cataloged: usize,
    /// Registros marcados como ausentes numa sincronização (PV-016).
    pub marked_missing: usize,
    pub errors: Vec<ImportError>,
}

/// Diretório autorizado para monitoramento (PV-016).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatchedDirectory {
    pub id: i64,
    pub path: String,
    pub created_at: String,
    pub last_scanned_at: Option<String>,
}

pub trait WatchedDirectoryRepository {
    /// Registra o diretório ou devolve o registro existente.
    fn add(&self, path: &str, now: &str) -> PersistenceResult<WatchedDirectory>;
    fn list(&self) -> PersistenceResult<Vec<WatchedDirectory>>;
    fn remove(&self, id: i64) -> PersistenceResult<()>;
    fn mark_scanned(&self, id: i64, scanned_at: &str) -> PersistenceResult<()>;
}

/// Grupo de mídias com o mesmo conteúdo (PV-017).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateGroup {
    pub hash: String,
    pub media: Vec<Media>,
}

/// Agrupa por hash idêntico; grupos de um item não são duplicados.
pub fn group_duplicates(media: Vec<Media>) -> Vec<DuplicateGroup> {
    let mut by_hash: std::collections::BTreeMap<String, Vec<Media>> =
        std::collections::BTreeMap::new();
    for item in media {
        if let Some(hash) = &item.hash {
            by_hash.entry(hash.clone()).or_default().push(item);
        }
    }
    by_hash
        .into_iter()
        .filter(|(_, items)| items.len() > 1)
        .map(|(hash, media)| DuplicateGroup { hash, media })
        .collect()
}

#[cfg(test)]
mod duplicate_tests {
    use super::*;

    fn media(id: i64, hash: Option<&str>) -> Media {
        Media {
            id,
            path: format!("/fotos/{id}.jpg"),
            file_name: format!("{id}.jpg"),
            media_type: MediaType::Photo,
            file_size: 10,
            width: None,
            height: None,
            duration_ms: None,
            taken_at: None,
            imported_at: "2026-12-28T00:00:00Z".to_string(),
            hash: hash.map(str::to_string),
            thumbnail_path: None,
            camera_make: None,
            camera_model: None,
            missing_at: None,
            tags: Vec::new(),
            is_favorite: false,
        }
    }

    #[test]
    fn groups_only_identical_hashes() {
        let groups = group_duplicates(vec![
            media(1, Some("aaa")),
            media(2, Some("bbb")),
            media(3, Some("aaa")),
            media(4, None),
        ]);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].hash, "aaa");
        assert_eq!(groups[0].media.len(), 2);
    }
}
