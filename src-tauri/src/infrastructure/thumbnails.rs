//! Serviço de miniaturas (PV-019).
//!
//! Formato definido: JPEG qualidade 80, no máximo 320×320 px,
//! preservando a proporção e sem ampliar imagens menores. O cache
//! fica no diretório de dados do app (`thumbnails/`), com nome
//! derivado de id + tamanho + mtime do original: se o arquivo mudar,
//! o nome muda e a miniatura antiga daquela mídia é removida.
//! Falha de decodificação vira erro tratável — a galeria mantém o
//! placeholder e o original nunca é alterado. Vídeos não têm
//! miniatura nesta issue (placeholder ▶).

use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::domain::{Media, MediaRepository, MediaType};

use super::database::Database;
use super::repositories::SqliteMediaRepository;

pub const THUMBNAIL_MAX_WIDTH: u32 = 320;
pub const THUMBNAIL_MAX_HEIGHT: u32 = 320;
pub const THUMBNAIL_JPEG_QUALITY: u8 = 80;

/// Garante a miniatura da mídia no cache e devolve o caminho dela.
/// `Ok(None)` para vídeo ou arquivo ausente (placeholder na galeria).
pub fn ensure_thumbnail(
    database: &Database,
    cache_dir: &Path,
    media_id: i64,
) -> Result<Option<PathBuf>, String> {
    let repository = SqliteMediaRepository::new(database);
    let media = repository
        .get_by_id(media_id)
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "mídia não encontrada no catálogo".to_string())?;
    if media.media_type != MediaType::Photo || media.missing_at.is_some() {
        return Ok(None);
    }
    let thumbnail = generate_thumbnail(&media, cache_dir)?;
    repository
        .update_thumbnail_path(media.id, Some(&thumbnail.to_string_lossy()))
        .map_err(|error| error.to_string())?;
    Ok(Some(thumbnail))
}

fn generate_thumbnail(media: &Media, cache_dir: &Path) -> Result<PathBuf, String> {
    let source = Path::new(&media.path);
    let metadata = std::fs::metadata(source)
        .map_err(|_| "arquivo original não encontrado ou inacessível".to_string())?;
    if !metadata.is_file() {
        return Err("o caminho catalogado não é um arquivo".to_string());
    }
    let modified = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    std::fs::create_dir_all(cache_dir)
        .map_err(|_| "não foi possível criar o cache de miniaturas".to_string())?;
    let target = cache_dir.join(format!("{}-{}-{}.jpg", media.id, metadata.len(), modified));
    if target.is_file()
        && std::fs::metadata(&target)
            .map(|meta| meta.len() > 0)
            .unwrap_or(false)
    {
        return Ok(target);
    }

    let decoded = image::ImageReader::open(source)
        .and_then(|reader| reader.with_guessed_format())
        .map_err(|_| "não foi possível ler a imagem original".to_string())?
        .decode()
        .map_err(|_| "não foi possível decodificar a imagem original".to_string())?;
    let thumbnail =
        if decoded.width() <= THUMBNAIL_MAX_WIDTH && decoded.height() <= THUMBNAIL_MAX_HEIGHT {
            decoded
        } else {
            decoded.thumbnail(THUMBNAIL_MAX_WIDTH, THUMBNAIL_MAX_HEIGHT)
        };

    // Escreve em temporário e renomeia: cache nunca fica com JPEG parcial.
    let temporary = cache_dir.join(format!(".{}-{}.tmp", media.id, std::process::id()));
    {
        let mut file = std::fs::File::create(&temporary)
            .map_err(|_| "não foi possível gravar a miniatura em cache".to_string())?;
        let encoder =
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut file, THUMBNAIL_JPEG_QUALITY);
        thumbnail
            .write_with_encoder(encoder)
            .map_err(|_| "não foi possível codificar a miniatura".to_string())?;
    }
    std::fs::rename(&temporary, &target)
        .map_err(|_| "não foi possível concluir a miniatura em cache".to_string())?;
    prune_stale(cache_dir, media.id, &target);
    Ok(target)
}

/// Remove miniaturas antigas da mesma mídia (original alterado).
fn prune_stale(cache_dir: &Path, media_id: i64, keep: &Path) {
    let prefix = format!("{media_id}-");
    if let Ok(entries) = std::fs::read_dir(cache_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with(&prefix) && name.ends_with(".jpg") && path != keep {
                let _ = std::fs::remove_file(path);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::NewMedia;

    fn catalog_photo(database: &Database, path: &Path, media_type: MediaType) -> Media {
        SqliteMediaRepository::new(database)
            .insert(&NewMedia {
                path: path.to_string_lossy().to_string(),
                file_name: path
                    .file_name()
                    .map(|name| name.to_string_lossy().to_string())
                    .unwrap_or_default(),
                media_type,
                file_size: std::fs::metadata(path)
                    .map(|meta| meta.len() as i64)
                    .unwrap_or(0),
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
            .expect("catalogar")
    }

    #[test]
    fn generates_caches_and_reuses_thumbnail() {
        let dir =
            std::env::temp_dir().join(format!("photovault-pv019-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("pasta");
        let source = dir.join("grande.png");
        image::DynamicImage::new_rgb8(800, 400)
            .save(&source)
            .expect("png de teste");
        let cache = dir.join("thumbnails");

        let database = Database::open_in_memory().expect("banco");
        let media = catalog_photo(&database, &source, MediaType::Photo);
        let first = ensure_thumbnail(&database, &cache, media.id)
            .expect("gerar")
            .expect("miniatura");
        assert!(first.is_file());
        let dimensions = image::image_dimensions(&first).expect("dimensões");
        assert_eq!(dimensions, (320, 160), "proporção preservada no teto 320");

        // Segunda chamada reusa o cache (mesmo caminho, sem regerar).
        let second = ensure_thumbnail(&database, &cache, media.id)
            .expect("reusar")
            .expect("miniatura");
        assert_eq!(first, second);
        let stored = SqliteMediaRepository::new(&database)
            .get_by_id(media.id)
            .expect("buscar")
            .expect("existe");
        assert_eq!(
            stored.thumbnail_path.as_deref(),
            Some(first.to_string_lossy().as_ref())
        );

        // Imagem menor que o teto não é ampliada.
        let small = dir.join("pequena.png");
        image::DynamicImage::new_rgb8(100, 50)
            .save(&small)
            .expect("png pequeno");
        let small_media = catalog_photo(&database, &small, MediaType::Photo);
        let small_thumb = ensure_thumbnail(&database, &cache, small_media.id)
            .expect("gerar pequena")
            .expect("miniatura pequena");
        assert_eq!(
            image::image_dimensions(&small_thumb).expect("dim"),
            (100, 50)
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_image_and_video_are_handled() {
        let dir =
            std::env::temp_dir().join(format!("photovault-pv019-erro-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("pasta");
        let corrupt = dir.join("corrompida.jpg");
        std::fs::write(&corrupt, b"isto nao e um jpeg").expect("corrompida");
        let video = dir.join("clip.mp4");
        std::fs::write(&video, b"video").expect("video");

        let database = Database::open_in_memory().expect("banco");
        let cache = dir.join("thumbnails");
        let corrupt_media = catalog_photo(&database, &corrupt, MediaType::Photo);
        assert!(ensure_thumbnail(&database, &cache, corrupt_media.id).is_err());
        let video_media = catalog_photo(&database, &video, MediaType::Video);
        assert_eq!(
            ensure_thumbnail(&database, &cache, video_media.id).expect("video sem miniatura"),
            None
        );
        assert!(ensure_thumbnail(&database, &cache, 999).is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
