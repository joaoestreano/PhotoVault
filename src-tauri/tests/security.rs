//! PV-032 — testes de segurança: caminhos, permissões, entradas
//! inválidas e exposição de dados. A revisão de dependências roda no
//! workflow `Dependency security` (npm audit + cargo audit) e no
//! Dependabot; aqui ficam as garantias verificáveis no código.

use std::fs;
use std::path::{Path, PathBuf};

use photovault_lib::domain::{MediaFilter, MediaRepository, MediaType, NewMedia};
use photovault_lib::infrastructure::access::{
    canonical_directory, canonical_file, ensure_within, is_within,
};
use photovault_lib::infrastructure::database::Database;
use photovault_lib::infrastructure::logging::sanitize;
use photovault_lib::infrastructure::repositories::SqliteMediaRepository;

fn manifest_file(relative: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    fs::read_to_string(&path).unwrap_or_else(|_| panic!("ler {}", path.display()))
}

#[test]
fn path_validation_blocks_traversal_and_wrong_kinds() {
    let root = std::env::temp_dir().join(format!("photovault-pv032-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("fotos")).expect("pastas");
    fs::write(root.join("fotos").join("a.jpg"), b"a").expect("foto");
    fs::write(root.join("segredo.txt"), b"s").expect("segredo");

    assert!(canonical_file(&root.join("fotos").join("a.jpg")).is_ok());
    assert!(canonical_file(&root.join("fotos")).is_err());
    assert!(canonical_directory(&root.join("fotos").join("a.jpg")).is_err());
    assert!(canonical_file(Path::new("")).is_err());
    assert!(canonical_file(Path::new("com\0nulo.jpg")).is_err());
    assert!(!is_within(
        &root.join("fotos").join("..").join("segredo.txt"),
        &root.join("fotos")
    ));
    assert!(
        ensure_within(
            &root.join("fotos").join("..").join("x"),
            &root.join("fotos")
        )
        .is_err()
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn permissions_are_minimal_and_csp_is_restrictive() {
    let capabilities = manifest_file("capabilities/default.json");
    assert!(capabilities.contains("dialog:allow-open"));
    assert!(capabilities.contains("dialog:allow-save"));
    for forbidden in ["fs:", "shell:", "opener:", "http:"] {
        assert!(
            !capabilities.contains(forbidden),
            "capability proibida presente: {forbidden}"
        );
    }
    let config = manifest_file("tauri.conf.json");
    for required in [
        "default-src 'self'",
        "object-src 'none'",
        "frame-src 'none'",
        "$APPDATA/thumbnails/**",
    ] {
        assert!(config.contains(required), "CSP/escopo sem {required}");
    }
    assert!(!config.contains("unsafe-eval"));
}

#[test]
fn invalid_inputs_do_not_break_search_or_inject_sql() {
    let database = Database::open_in_memory().expect("banco");
    let repository = SqliteMediaRepository::new(&database);
    repository
        .insert(&NewMedia {
            path: "/fotos/a.jpg".to_string(),
            file_name: "a.jpg".to_string(),
            media_type: MediaType::Photo,
            file_size: 1,
            width: None,
            height: None,
            duration_ms: None,
            taken_at: None,
            imported_at: "2026-12-30T12:00:00Z".to_string(),
            hash: None,
            thumbnail_path: None,
            camera_make: None,
            camera_model: None,
        })
        .expect("inserir");
    for query in [
        "' OR 1=1 --",
        "%",
        "_",
        "\\",
        "a.jpg'; DROP TABLE media; --",
    ] {
        let filter = MediaFilter {
            query: Some(query.to_string()),
            ..Default::default()
        };
        let results = repository.search(&filter).expect("busca segura");
        assert!(results.len() <= 1, "consulta {query:?} vazou registros");
    }
    assert_eq!(repository.list().expect("tabela intacta").len(), 1);
}

#[test]
fn logs_do_not_expose_full_paths() {
    let detail = "falha em C:\\Users\\Joao\\Fotos da Viagem\\praia.jpg ao importar";
    let sanitized = sanitize(detail);
    assert!(
        !sanitized.contains("Joao"),
        "log vazou caminho: {sanitized}"
    );
    assert!(!sanitized.contains("praia.jpg"));
    let unix = sanitize("erro em /home/joao/fotos/praia.jpg");
    assert!(!unix.contains("/home/joao"), "log vazou caminho: {unix}");
}

#[test]
fn dependency_manifests_have_no_unused_opener() {
    let cargo = manifest_file("Cargo.toml");
    assert!(!cargo.contains("tauri-plugin-opener"));
    let package = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("raiz")
            .join("package.json"),
    )
    .expect("package.json");
    assert!(!package.contains("plugin-opener"));
}
