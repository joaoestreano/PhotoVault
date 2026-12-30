//! PV-033 — integração e aceitação: o fluxo completo do usuário,
//! da importação à visualização, sobre um banco em arquivo real.

use std::fs;
use std::path::PathBuf;

use photovault_lib::domain::{
    AlbumRepository, FavoriteRepository, MediaFilter, MediaRepository, TagRepository,
};
use photovault_lib::infrastructure::backup::{export_backup, restore_backup};
use photovault_lib::infrastructure::database::Database;
use photovault_lib::infrastructure::files::{find_duplicates, import_paths, index_directory};
use photovault_lib::infrastructure::repositories::{
    SqliteAlbumRepository, SqliteFavoriteRepository, SqliteMediaRepository, SqliteTagRepository,
};
use photovault_lib::infrastructure::thumbnails::ensure_thumbnail;

const NOW: &str = "2026-12-30T12:00:00Z";
/// PNG 1×1 válido, gerado para o teste de miniatura/visualização.
const PNG_1X1: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
    0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
    0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE,
    0x42, 0x60, 0x82,
];

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("photovault-pv033-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("criar diretório");
    dir
}

#[test]
fn full_flow_import_index_persist_organize_and_visualize() {
    let root = temp_dir("fluxo");
    let photos = root.join("fotos");
    fs::create_dir_all(photos.join("viagem")).expect("pastas");
    let beach = photos.join("praia.png");
    let copy = photos.join("viagem").join("praia-copia.png");
    fs::write(&beach, PNG_1X1).expect("foto");
    fs::write(&copy, PNG_1X1).expect("cópia idêntica");
    fs::write(photos.join("video.mp4"), b"video").expect("vídeo");

    let db_path = root.join("photovault.db");
    let database = Database::open(&db_path).expect("abrir banco em arquivo");

    // Importação: arquivo avulso entra; repetir não duplica.
    let imported = import_paths(&database, &[beach.to_string_lossy().into_owned()]);
    assert_eq!(imported.imported, 1);
    assert_eq!(
        import_paths(&database, &[beach.to_string_lossy().into_owned()]).imported,
        0
    );

    // Indexação: a pasta inteira entra sem duplicar o já importado.
    let indexed = index_directory(&database, &photos);
    assert_eq!(indexed.imported, 2);
    let repository = SqliteMediaRepository::new(&database);
    assert_eq!(repository.list().expect("catálogo").len(), 3);

    // Organização: álbum, tag e favorito sobre a mesma mídia.
    let beach_media = repository
        .get_by_path(&beach.to_string_lossy())
        .expect("buscar")
        .or_else(|| {
            repository
                .list()
                .expect("listar")
                .into_iter()
                .find(|media| media.file_name == "praia.png")
        })
        .expect("mídia da praia");
    let albums = SqliteAlbumRepository::new(&database);
    let album = albums.create("Viagem", None, NOW).expect("álbum");
    albums
        .add_media(album.id, beach_media.id, NOW)
        .expect("adicionar");
    let tags = SqliteTagRepository::new(&database);
    let tag = tags.create_or_get("praia", NOW).expect("tag");
    tags.tag_media(beach_media.id, tag.id).expect("associar");
    let favorites = SqliteFavoriteRepository::new(&database);
    favorites.add(beach_media.id, NOW).expect("favoritar");

    // Visualização: busca encontra, miniatura é gerada, duplicados agrupam.
    let filter = MediaFilter {
        query: Some("praia".to_string()),
        favorites_only: true,
        ..Default::default()
    };
    assert_eq!(repository.search(&filter).expect("busca").len(), 1);
    let thumbnail = ensure_thumbnail(&database, &root.join("thumbnails"), beach_media.id)
        .expect("miniatura")
        .expect("foto tem miniatura");
    assert!(thumbnail.is_file());
    let (groups, errors) = find_duplicates(&database);
    assert!(errors.is_empty());
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].media.len(), 2);

    // Persistência: fechar e reabrir o arquivo mantém tudo.
    drop(database);
    let reopened = Database::open(&db_path).expect("reabrir banco");
    let repository = SqliteMediaRepository::new(&reopened);
    assert_eq!(repository.list().expect("catálogo persistido").len(), 3);
    assert_eq!(
        SqliteAlbumRepository::new(&reopened)
            .list_media(album.id)
            .expect("álbum persistido")
            .len(),
        1
    );
    assert!(
        SqliteFavoriteRepository::new(&reopened)
            .is_favorite(beach_media.id)
            .expect("favorito persistido")
    );

    // Backup e restauração fecham o ciclo sem perder o catálogo.
    let backup = root.join("catalogo.pvbackup");
    export_backup(&reopened, &backup).expect("exportar backup");
    restore_backup(&reopened, &backup, &root.join("seguranca")).expect("restaurar backup");
    assert_eq!(
        SqliteMediaRepository::new(&reopened)
            .list()
            .expect("catálogo restaurado")
            .len(),
        3
    );
    assert_eq!(fs::read(&beach).expect("original intacto"), PNG_1X1);
    let _ = fs::remove_dir_all(&root);
}
