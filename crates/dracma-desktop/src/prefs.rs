//! Preferências do usuário em arquivos pequenos de `$XDG_CONFIG_HOME/dracma` (ou `~/.config/dracma`).

use std::env;
use std::fs;
use std::path::PathBuf;

/// `$XDG_CONFIG_HOME/dracma` ou `~/.config/dracma`.
fn folder() -> Option<PathBuf> {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("dracma"))
}

/// O texto guardado em `name`, se houver.
pub fn read(name: &str) -> Option<String> {
    fs::read_to_string(folder()?.join(name)).ok()
}

/// Guarda `value` em `name`; falha de disco não é motivo para incomodar o usuário.
pub fn write(name: &str, value: &str) {
    if let Some(folder) = folder() {
        let _ = fs::create_dir_all(&folder);
        let _ = fs::write(folder.join(name), value);
    }
}
