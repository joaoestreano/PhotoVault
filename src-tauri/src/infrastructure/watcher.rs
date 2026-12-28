//! Monitoramento de pastas (PV-016).
//!
//! Uma thread de fundo sincroniza os diretórios monitorados a cada
//! poucos segundos (varredura periódica, sem dependência externa):
//! arquivos novos entram no catálogo, removidos são marcados
//! ausentes e os que voltam têm a marca limpa. Quando o catálogo
//! muda, o frontend recebe o evento `catalog-changed`.
//!
//! Limitação conhecida: não é notificação instantânea do sistema
//! operacional; a detecção acontece no ciclo seguinte (5s). Arquivo
//! alterado no meio da varredura é reconciliado no ciclo seguinte,
//! sem duplicar registros.

use std::sync::Arc;
use std::time::Duration;

use tauri::{AppHandle, Emitter};

use super::database::Database;
use super::files::sync_all_watched;

const INTERVAL: Duration = Duration::from_secs(5);

pub fn spawn(database: Arc<Database>, app: AppHandle) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(INTERVAL);
            if sync_all_watched(&database) {
                let _ = app.emit("catalog-changed", ());
            }
        }
    });
}
