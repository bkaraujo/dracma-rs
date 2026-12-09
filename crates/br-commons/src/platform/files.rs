//! Operações de arquivo independentes de SO (`FileSystem.create/copy/move`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::resolve_target;
use crate::strings;

/// Cria, em `root`, os diretórios `names` (em minúsculas). Não faz nada se `root` não existe ou `names` é vazio.
/// Tenta todos; devolve o primeiro erro.
///
/// # Errors
/// Falha de E/S ao criar algum diretório.
pub fn create(root: &Path, names: &[&str]) -> io::Result<()> {
    if names.is_empty() || !root.exists() {
        return Ok(());
    }
    let mut first = Ok(());
    for name in names {
        if let Err(error) = fs::create_dir_all(root.join(strings::lower(name))) {
            first = first.and(Err(error));
        }
    }
    first
}

/// Grava `bytes` em `target`, criando ou substituindo o arquivo; o diretório pai precisa existir.
///
/// # Errors
/// Falha de E/S (diretório ausente, sem permissão).
pub fn copy(bytes: &[u8], target: &Path) -> io::Result<()> {
    fs::write(target, bytes)
}

/// Move `source` para `target` (se for um diretório, para dentro dele); renomeia e, se não der
/// (outro volume), copia e apaga. Devolve o destino final.
///
/// # Errors
/// Falha de E/S na cópia ou na remoção.
pub fn move_path(source: &Path, target: &Path) -> io::Result<PathBuf> {
    let resolved = resolve_target(source, target);
    if fs::rename(source, &resolved).is_ok() {
        return Ok(resolved);
    }
    fs::copy(source, &resolved)?;
    fs::remove_file(source)?;
    Ok(resolved)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("br-commons-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Regressão: `copy` recusava todo destino gravável e não escrevia nada.
    #[test]
    fn copy_creates_a_new_file() {
        let dir = temp_dir("copy-new");
        let target = dir.join("new.txt");

        copy("olá".as_bytes(), &target).unwrap();

        assert_eq!(fs::read_to_string(&target).unwrap(), "olá");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn copy_replaces_an_existing_file() {
        let dir = temp_dir("copy-replace");
        let target = dir.join("old.txt");
        fs::write(&target, "antigo, mais longo").unwrap();

        copy(b"novo", &target).unwrap();

        assert_eq!(fs::read_to_string(&target).unwrap(), "novo");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn copy_into_a_missing_directory_writes_nothing() {
        let dir = temp_dir("copy-missing");
        let target = dir.join("missing").join("file.txt");

        assert!(copy(&[1], &target).is_err());

        assert!(!target.exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn create_lowercases_and_move_goes_into_a_directory() {
        let dir = temp_dir("create-move");
        create(&dir, &["Logs", "DATA"]).unwrap();
        assert!(dir.join("logs").is_dir() && dir.join("data").is_dir());

        let source = dir.join("a.txt");
        fs::write(&source, "x").unwrap();
        let moved = move_path(&source, &dir.join("logs")).unwrap();

        assert_eq!(moved, dir.join("logs").join("a.txt"));
        assert!(!source.exists() && moved.is_file());
        fs::remove_dir_all(dir).unwrap();
    }
}
