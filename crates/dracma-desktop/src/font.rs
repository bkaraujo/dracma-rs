//! A fonte Inter (SIL OFL, `fonts/Inter-LICENSE.txt`), a mesma do OpenBoard, embutida no executável.

use br_commons::gui::gtk;
use std::env;
use std::fs;
use std::path::PathBuf;

const INTER: &[u8] = include_bytes!("../fonts/InterVariable.ttf");

/// Torna a Inter visível só a este processo: grava o arquivo no cache do usuário (se mudou) e o entrega ao fontconfig.
///
/// Falha em silêncio: a fonte do desktop assume.
pub fn load() {
    let Some(path) = cache().map(|folder| folder.join("InterVariable.ttf")) else {
        return;
    };
    let current = fs::metadata(&path).is_ok_and(|meta| meta.len() == INTER.len() as u64);
    if !current {
        let written = path
            .parent()
            .is_some_and(|folder| fs::create_dir_all(folder).is_ok())
            && fs::write(&path, INTER).is_ok();
        if !written {
            return;
        }
    }
    gtk::add_font_file(&path);
}

/// `$XDG_CACHE_HOME/dracma` ou `~/.cache/dracma`.
fn cache() -> Option<PathBuf> {
    let base = env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))?;
    Some(base.join("dracma"))
}
