//! Controle de acesso ao sistema de arquivos (PV-026).
//!
//! O frontend nunca recebe uma primitiva genérica de leitura/escrita:
//! ele só pode pedir operações de catálogo. Caminhos vindos da interface
//! são tratados como não confiáveis e validados aqui antes de qualquer
//! operação. A autorização nasce de uma escolha explícita do usuário no
//! seletor nativo (importar/indexar/monitorar) ou de um registro já
//! catalogado; não existe comando que leia um caminho arbitrário.

use std::path::{Component, Path, PathBuf};

/// Limites defensivos para argumentos vindos do frontend.
pub const MAX_IMPORT_PATHS: usize = 1_000;
pub const MAX_PATH_CHARS: usize = 4_096;

fn validate_raw_path(path: &Path) -> Result<(), String> {
    let text = path.to_string_lossy();
    if text.trim().is_empty() {
        return Err("caminho vazio".to_string());
    }
    if text.chars().count() > MAX_PATH_CHARS {
        return Err("caminho longo demais".to_string());
    }
    if text.contains('\0') {
        return Err("caminho inválido".to_string());
    }
    Ok(())
}

/// Canonicaliza um arquivo existente e confirma que é arquivo regular.
/// A canonicalização resolve `.`/`..` e links simbólicos antes de
/// qualquer comparação de escopo, impedindo fuga por travessia.
pub fn canonical_file(path: &Path) -> Result<PathBuf, String> {
    validate_raw_path(path)?;
    let canonical = std::fs::canonicalize(path)
        .map_err(|_| "arquivo não encontrado ou inacessível".to_string())?;
    if !canonical.is_file() {
        return Err("o caminho não é um arquivo".to_string());
    }
    Ok(canonical)
}

/// Canonicaliza um diretório autorizado pelo usuário. A raiz do sistema
/// de arquivos é recusada: indexar/monitorar o disco inteiro não é um
/// escopo razoável para a biblioteca e exporia áreas fora da intenção.
pub fn canonical_directory(path: &Path) -> Result<PathBuf, String> {
    validate_raw_path(path)?;
    let canonical = std::fs::canonicalize(path)
        .map_err(|_| "diretório não encontrado ou inacessível".to_string())?;
    if !canonical.is_dir() {
        return Err("o caminho não é um diretório".to_string());
    }
    if canonical.parent().is_none() {
        return Err("escolha uma pasta específica, não a raiz do disco".to_string());
    }
    Ok(canonical)
}

/// `true` se `path` (já canonicalizado ou não) está dentro de `root`
/// após resolver travessias e links. Comparação por componentes, nunca
/// por prefixo textual (`/fotos-mal` não está em `/fotos`).
pub fn is_within(path: &Path, root: &Path) -> bool {
    let Ok(path) = std::fs::canonicalize(path) else {
        return false;
    };
    let Ok(root) = std::fs::canonicalize(root) else {
        return false;
    };
    path == root || path.starts_with(&root)
}

/// Normaliza lexicalmente um caminho absoluto removendo `.` e resolvendo
/// `..` sem tocar o disco. Útil para comparar escopos de caminhos que
/// ainda serão criados (ex.: destino de backup, PV-029).
pub fn normalize_absolute(path: &Path) -> Option<PathBuf> {
    if !path.is_absolute() {
        return None;
    }
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !normalized.pop() {
                    return None;
                }
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    Some(normalized)
}

/// Confirma que um caminho (existente ou a criar) permanece dentro de um
/// diretório autorizado, mesmo com `..` no meio.
pub fn ensure_within(path: &Path, root: &Path) -> Result<PathBuf, String> {
    let normalized = normalize_absolute(path).ok_or_else(|| "caminho inválido".to_string())?;
    let root = normalize_absolute(root).ok_or_else(|| "diretório inválido".to_string())?;
    if normalized == root || normalized.starts_with(&root) {
        Ok(normalized)
    } else {
        Err("operação fora do diretório autorizado".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(name: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("photovault-pv026-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("fotos").join("viagem")).expect("pastas");
        std::fs::write(root.join("fotos").join("a.jpg"), b"a").expect("a.jpg");
        std::fs::write(root.join("segredo.txt"), b"s").expect("segredo");
        root
    }

    #[test]
    fn canonicalizes_and_rejects_wrong_kind() {
        let root = temp_root("kind");
        let file = canonical_file(&root.join("fotos").join("..").join("fotos").join("a.jpg"))
            .expect("arquivo com travessia interna");
        assert!(file.ends_with("a.jpg"));
        assert!(
            canonical_file(&root.join("fotos")).is_err(),
            "pasta não é arquivo"
        );
        assert!(canonical_directory(&root.join("fotos").join("a.jpg")).is_err());
        assert!(canonical_file(&root.join("nao-existe.jpg")).is_err());
        assert!(canonical_file(Path::new("")).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn scope_check_uses_components_not_text_prefix() {
        let root = temp_root("scope");
        let photos = root.join("fotos");
        assert!(is_within(&photos.join("a.jpg"), &photos));
        assert!(is_within(&photos.join("viagem"), &photos));
        assert!(!is_within(&root.join("segredo.txt"), &photos));
        // Travessia para fora do escopo é detectada após canonicalizar.
        assert!(!is_within(&photos.join("..").join("segredo.txt"), &photos));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn ensure_within_blocks_parent_traversal() {
        // Raiz absoluta de verdade também no Windows (com unidade).
        let base = std::env::temp_dir().join("photovault-pv026-lexical");
        let root = base.join("fotos");
        assert_eq!(
            ensure_within(&root.join("viagem").join("a.jpg"), &root).expect("dentro"),
            root.join("viagem").join("a.jpg")
        );
        assert!(ensure_within(&root.join("..").join("segredo.txt"), &root).is_err());
        assert!(ensure_within(&base.join("fotos-mal").join("a.jpg"), &root).is_err());
        assert!(ensure_within(Path::new("relativo/a.jpg"), &root).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn symlink_escape_is_detected() {
        let root = temp_root("symlink");
        let link = root.join("fotos").join("atalho.txt");
        std::os::unix::fs::symlink(root.join("segredo.txt"), &link).expect("link");
        assert!(
            !is_within(&link, &root.join("fotos")),
            "link para fora do escopo não conta como dentro"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
