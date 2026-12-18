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

mod application;
mod commands;
mod domain;
mod infrastructure;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
