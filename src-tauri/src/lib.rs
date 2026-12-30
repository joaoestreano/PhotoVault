//! PhotoVault — biblioteca principal do backend Tauri.
//!
//! Estrutura modular em camadas (PV-007), conforme
//! `docs/architecture/README.md`:
//!
//! - `commands`: apresentação — comandos Tauri registrados;
//! - `application`: casos de uso e coordenação de fluxos;
//! - `domain`: entidades, regras e interfaces, sem tecnologia;
//! - `infrastructure`: SQLite, arquivos, metadados, thumbnails, logging.
//!
//! Limites de dependência: `commands` → `application` → `domain`;
//! `infrastructure` implementa interfaces de `domain` e nunca é
//! acessada diretamente por `commands`. O frontend só alcança o backend
//! pelos comandos registrados aqui.

pub mod application;
mod commands;
// `domain` e `infrastructure` são públicos para que as entidades,
// interfaces e repositórios da PV-010 façam parte da API da biblioteca;
// com os módulos privados, o Clippy do CI (`-D warnings`) apontava todo
// esse código como `dead_code`, pois ele ainda só é exercitado nos testes
// até os comandos da PV-011 consumi-lo.
pub mod domain;
pub mod infrastructure;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // Inicialização do banco (PV-010): abre/cria o SQLite no
            // diretório de dados do app, aplica as migrations e deixa a
            // conexão disponível como estado para os próximos comandos.
            // O frontend nunca acessa o banco diretamente.
            use tauri::Manager;

            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            // Log local de diagnóstico (PV-027), sem caminhos completos.
            infrastructure::logging::init(data_dir.join("logs").join("photovault.log"));
            infrastructure::logging::log_event(
                infrastructure::logging::Level::Info,
                "startup",
                "aplicativo iniciado",
            );
            let database =
                infrastructure::database::Database::open(&data_dir.join("photovault.db"))
                    .map_err(|error| error.to_string())?;
            let database = std::sync::Arc::new(database);
            infrastructure::watcher::spawn(database.clone(), app.handle().clone());
            // Cache de miniaturas (PV-019) liberado no asset protocol;
            // nenhum outro diretório é exposto à WebView por padrão.
            let thumbnails_dir = data_dir.join("thumbnails");
            std::fs::create_dir_all(&thumbnails_dir)?;
            let _ = app
                .asset_protocol_scope()
                .allow_directory(&thumbnails_dir, false);
            app.manage(commands::AppPaths { data_dir });
            app.manage(database);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_media,
            commands::import_files,
            commands::index_directory,
            commands::list_watched_directories,
            commands::add_watched_directory,
            commands::remove_watched_directory,
            commands::sync_watched_directories,
            commands::find_duplicates,
            commands::refresh_metadata,
            commands::get_thumbnail,
            commands::list_albums,
            commands::create_album,
            commands::update_album,
            commands::delete_album,
            commands::list_album_media,
            commands::add_media_to_album,
            commands::remove_media_from_album,
            commands::list_tags,
            commands::create_tag,
            commands::rename_tag,
            commands::delete_tag,
            commands::tag_media,
            commands::untag_media,
            commands::list_media_by_tag,
            commands::set_favorite,
            commands::list_favorites,
            commands::search_media,
            commands::search_media_page,
            commands::authorize_media,
            commands::export_backup,
            commands::restore_backup
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
