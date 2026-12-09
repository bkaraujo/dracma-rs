//! As fontes embutidas no executável: a Inter (SIL OFL, `fonts/Inter-LICENSE.txt`), a mesma do OpenBoard, e a Font Awesome
//! Free sólida (ícones da barra lateral; `fonts/FontAwesome-LICENSE.txt`).

use br_commons::gui::gtk;
use std::env;
use std::fs;
use std::path::PathBuf;

const INTER: &[u8] = include_bytes!("../fonts/InterVariable.ttf");
const AWESOME: &[u8] = include_bytes!("../fonts/FontAwesomeSolid.ttf");

/// Torna as fontes visíveis só a este processo: grava cada arquivo no cache do usuário (se mudou) e o entrega ao fontconfig.
///
/// Falha em silêncio: a fonte do desktop assume.
pub fn load() {
    let Some(folder) = cache() else {
        return;
    };
    for (name, bytes) in [
        ("InterVariable.ttf", INTER),
        ("FontAwesomeSolid.ttf", AWESOME),
    ] {
        let path = folder.join(name);
        let current = fs::metadata(&path).is_ok_and(|meta| meta.len() == bytes.len() as u64);
        if !current {
            let written = fs::create_dir_all(&folder).is_ok() && fs::write(&path, bytes).is_ok();
            if !written {
                continue;
            }
        }
        gtk::add_font_file(&path);
    }
}

/// `$XDG_CACHE_HOME/dracma` ou `~/.cache/dracma`.
fn cache() -> Option<PathBuf> {
    let base = env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))?;
    Some(base.join("dracma"))
}
