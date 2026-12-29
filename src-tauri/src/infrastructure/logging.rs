//! Logging local do backend (PV-027).
//!
//! Um arquivo texto no diretório de dados do app
//! (`logs/photovault.log`), com rotação simples por tamanho. O log é
//! para diagnóstico local: registra operação, nível e código do erro,
//! nunca conteúdo de mídia, credenciais ou caminhos completos —
//! caminhos absolutos são redigidos antes de gravar.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::application::catalog::now_iso;

/// Acima deste tamanho o log rotaciona para `photovault.log.1`.
pub const MAX_LOG_BYTES: u64 = 1_048_576;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Info,
    Warn,
    Error,
}

impl Level {
    fn as_str(&self) -> &'static str {
        match self {
            Level::Info => "INFO",
            Level::Warn => "WARN",
            Level::Error => "ERROR",
        }
    }
}

static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();

/// Define o arquivo de log (chamado uma vez na inicialização).
pub fn init(path: PathBuf) {
    let _ = LOG_PATH.set(path);
}

/// Registra um evento se o log estiver inicializado. Falha de escrita
/// nunca interrompe a operação do usuário.
pub fn log_event(level: Level, operation: &str, detail: &str) {
    if let Some(path) = LOG_PATH.get() {
        let _ = write_log(path, level, operation, detail);
    }
}

/// Redige caminhos absolutos e caracteres de controle de um detalhe
/// antes de ele ir para o log ou para qualquer mensagem persistida.
pub fn sanitize(detail: &str) -> String {
    // Caminhos absolutos podem conter espaços ("Fotos da Viagem"):
    // ao detectar o início de um caminho, redige até a aspa de
    // fechamento ou até o fim do detalhe — perder o restante da
    // mensagem é preferível a vazar parte do caminho.
    let chars: Vec<char> = detail.chars().collect();
    let mut sanitized = String::with_capacity(detail.len());
    let mut index = 0;
    while index < chars.len() {
        if path_starts_at(&chars, index) {
            let quoted = index > 0 && matches!(chars[index - 1], '"' | '\'');
            sanitized.push_str("[caminho]");
            index = if quoted {
                let quote = chars[index - 1];
                let mut end = index;
                while end < chars.len() && chars[end] != quote {
                    end += 1;
                }
                end
            } else {
                chars.len()
            };
            continue;
        }
        if !chars[index].is_control() {
            sanitized.push(chars[index]);
        }
        index += 1;
    }
    sanitized.chars().take(500).collect()
}

fn path_starts_at(chars: &[char], index: usize) -> bool {
    // Início de token: começo do texto ou após espaço/aspa/parêntese.
    let boundary =
        index == 0 || matches!(chars[index - 1], ' ' | '\t' | '"' | '\'' | '(' | ':' | '=');
    if !boundary {
        return false;
    }
    let rest: String = chars[index..].iter().take(3).collect();
    rest.starts_with('/')
        || rest.starts_with("\\\\")
        || (rest.len() == 3
            && rest.as_bytes()[0].is_ascii_alphabetic()
            && rest.as_bytes()[1] == b':'
            && matches!(rest.as_bytes()[2], b'\\' | b'/'))
}

/// Grava uma linha `instante NÍVEL operação detalhe`, rotacionando se
/// o arquivo passar do limite.
pub fn write_log(path: &Path, level: Level, operation: &str, detail: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if std::fs::metadata(path)
        .map(|meta| meta.len() >= MAX_LOG_BYTES)
        .unwrap_or(false)
    {
        let rotated = path.with_extension("log.1");
        let _ = std::fs::remove_file(&rotated);
        let _ = std::fs::rename(path, &rotated);
    }
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    writeln!(
        file,
        "{} {} {} {}",
        now_iso(),
        level.as_str(),
        sanitize(operation),
        sanitize(detail)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_redacts_absolute_paths_and_controls() {
        let detail =
            "falha em /home/joao/Fotos/praia.jpg e C:\\Users\\joao\\segredo.txt\nnova linha";
        let sanitized = sanitize(detail);
        assert!(!sanitized.contains("/home/joao"), "{sanitized}");
        assert!(!sanitized.contains("segredo"), "{sanitized}");
        assert!(sanitized.contains("[caminho]"));
        assert!(!sanitized.contains('\n'));
        // Caminho com espaços não vaza o restante.
        let spaced = sanitize("falha em C:\\Users\\João Victor\\Fotos da Viagem\\praia.jpg");
        assert!(!spaced.contains("Viagem"), "{spaced}");
        assert!(!spaced.contains("praia"), "{spaced}");
        let unix = sanitize("falha em /home/joao/Fotos da Viagem/praia.jpg");
        assert!(!unix.contains("Viagem"), "{unix}");
    }

    #[test]
    fn writes_and_rotates_log() {
        let dir = std::env::temp_dir().join(format!("photovault-pv027-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("logs").join("photovault.log");
        write_log(&path, Level::Info, "startup", "aplicativo iniciado").expect("gravar");
        write_log(&path, Level::Error, "list_media", "codigo=persistence").expect("gravar");
        let contents = std::fs::read_to_string(&path).expect("ler log");
        assert!(contents.contains("INFO startup"));
        assert!(contents.contains("ERROR list_media codigo=persistence"));

        // Arquivo acima do limite rotaciona na próxima escrita.
        std::fs::write(&path, vec![b'x'; (MAX_LOG_BYTES + 1) as usize]).expect("encher");
        write_log(&path, Level::Warn, "rotate", "teste").expect("rotacionar");
        assert!(path.with_extension("log.1").is_file());
        assert!(
            std::fs::read_to_string(&path)
                .expect("novo log")
                .contains("WARN rotate")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
