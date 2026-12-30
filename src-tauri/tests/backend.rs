//! PV-031 — testes automatizados do backend por camada.
//! Complementa os testes unitários dos módulos com fluxos que cruzam
//! domínio, aplicação, repositórios e operações de arquivos.

use std::fs;
use std::path::{Path, PathBuf};

use photovault_lib::application::catalog::{iso_from_unix_seconds, media_type_for_path};
use photovault_lib::domain::{
    AlbumRepository, FavoriteRepository, MediaFilter, MediaRepository, MediaType, NewMedia,
    PersistenceError, TagRepository, group_duplicates,
};
use photovault_lib::infrastructure::backup::{export_backup, restore_backup};
use photovault_lib::infrastructure::database::Database;
use photovault_lib::infrastructure::files::{import_paths, index_directory};
use photovault_lib::infrastructure::repositories::{
    SqliteAlbumRepository, SqliteFavoriteRepository, SqliteMediaRepository, SqliteTagRepository,
};

const NOW: &str = "2026-12-30T12:00:00Z";

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("photovault-pv031-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("criar diretório temporário");
    dir
}

fn new_media(path: &str, name: &str, media_type: MediaType) -> NewMedia {
    NewMedia {
        path: path.to_string(),
        file_name: name.to_string(),
        media_type,
        file_size: 42,
        width: None,
        height: None,
        duration_ms: None,
        taken_at: None,
        imported_at: NOW.to_string(),
        hash: None,
        thumbnail_path: None,
        camera_make: None,
        camera_model: None,
    }
}

#[test]
fn domain_rules_group_duplicates_and_media_type_names() {
    assert_eq!(MediaType::Photo.as_str(), "photo");
    assert_eq!(MediaType::Video.as_str(), "video");
    let database = Database::open_in_memory().expect("banco");
    let repository = SqliteMediaRepository::new(&database);
    let mut first = new_media("/fotos/a.jpg", "a.jpg", MediaType::Photo);
    first.hash = Some("mesmo".to_string());
    let mut second = new_media("/fotos/b.jpg", "b.jpg", MediaType::Photo);
    second.hash = Some("mesmo".to_string());
    let third = new_media("/fotos/c.jpg", "c.jpg", MediaType::Photo);
    for item in [first, second, third] {
        repository.insert(&item).expect("inserir");
    }
    let groups = group_duplicates(repository.list().expect("listar"));
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].media.len(), 2);
}

#[test]
fn use_cases_classify_extensions_and_format_time() {
    assert_eq!(
        media_type_for_path(Path::new("FOTO.JPEG")),
        Some(MediaType::Photo)
    );
    assert_eq!(
        media_type_for_path(Path::new("clip.webm")),
        Some(MediaType::Video)
    );
    assert_eq!(media_type_for_path(Path::new("documento.pdf")), None);
    assert_eq!(iso_from_unix_seconds(0), "1970-01-01T00:00:00Z");
}

#[test]
fn repositories_search_filter_paginate_and_organize() {
    let database = Database::open_in_memory().expect("banco");
    let media = SqliteMediaRepository::new(&database);
    let photo = media
        .insert(&new_media(
            "/fotos/praia.jpg",
            "praia.jpg",
            MediaType::Photo,
        ))
        .expect("foto");
    media
        .insert(&new_media(
            "/videos/praia.mp4",
            "praia.mp4",
            MediaType::Video,
        ))
        .expect("vídeo");

    let filter = MediaFilter {
        query: Some("praia".to_string()),
        media_type: Some(MediaType::Photo),
        ..Default::default()
    };
    let page = media.search_page(&filter, 1, 0).expect("página");
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].id, photo.id);

    let albums = SqliteAlbumRepository::new(&database);
    let album = albums.create("Viagem", None, NOW).expect("álbum");
    albums
        .add_media_batch(album.id, &[photo.id], NOW)
        .expect("adicionar em lote");
    assert_eq!(albums.list_media(album.id).expect("mídias").len(), 1);

    let tags = SqliteTagRepository::new(&database);
    let tag = tags
        .tag_media_batch("Praia", &[photo.id], NOW)
        .expect("tag em lote");
    assert_eq!(tags.list_media(tag.id).expect("mídias da tag").len(), 1);

    let favorites = SqliteFavoriteRepository::new(&database);
    favorites.add(photo.id, NOW).expect("favoritar");
    assert!(favorites.is_favorite(photo.id).expect("consultar"));
    favorites.remove(photo.id).expect("desfavoritar");
    assert!(!favorites.is_favorite(photo.id).expect("consultar de novo"));
}

#[test]
fn file_operations_import_index_and_report_errors_without_touching_originals() {
    let dir = temp_dir("arquivos");
    let photo = dir.join("foto.jpg");
    fs::write(&photo, b"conteudo-original").expect("escrever foto");
    fs::write(dir.join("notas.txt"), b"ignorar").expect("escrever texto");
    let database = Database::open_in_memory().expect("banco");

    let summary = import_paths(
        &database,
        &[
            photo.to_string_lossy().into_owned(),
            dir.join("nao-existe.jpg").to_string_lossy().into_owned(),
        ],
    );
    assert_eq!(summary.imported, 1);
    assert_eq!(summary.errors.len(), 1);
    assert_eq!(
        fs::read(&photo).expect("original intacto"),
        b"conteudo-original"
    );

    // Reimportar/indexar não duplica o registro.
    let indexed = index_directory(&database, &dir);
    assert_eq!(indexed.imported, 0);
    let repository = SqliteMediaRepository::new(&database);
    assert_eq!(repository.list().expect("listar").len(), 1);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn error_handling_rejects_invalid_backup_and_keeps_catalog() {
    let dir = temp_dir("backup");
    let database = Database::open_in_memory().expect("banco");
    let repository = SqliteMediaRepository::new(&database);
    repository
        .insert(&new_media("/fotos/a.jpg", "a.jpg", MediaType::Photo))
        .expect("inserir");

    let destination = dir.join("catalogo.pvbackup");
    export_backup(&database, &destination).expect("exportar");
    assert!(destination.exists());

    let invalid = dir.join("invalido.pvbackup");
    fs::write(&invalid, b"nao e um backup").expect("escrever inválido");
    assert!(restore_backup(&database, &invalid, &dir).is_err());
    assert_eq!(repository.list().expect("catálogo intacto").len(), 1);

    let message = PersistenceError::NotFound.to_string();
    assert!(message.contains("não encontrado"));
    let _ = fs::remove_dir_all(&dir);
}
