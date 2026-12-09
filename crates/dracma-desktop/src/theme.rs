//! Tema claro/escuro: as paletas do DRACMA web, a escolha do usuário (guardada em disco) e o acompanhamento do sistema.

use std::env;
use std::fs;
use std::path::PathBuf;

/// A escolha do usuário.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    /// Segue o sistema.
    System,
    /// Sempre claro.
    Light,
    /// Sempre escuro.
    Dark,
}

impl Theme {
    /// As opções, na ordem do seletor.
    pub const ALL: [Self; 3] = [Self::Light, Self::Dark, Self::System];

    /// Nome gravado em disco.
    fn name(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|theme| theme.name() == text.trim())
    }

    /// Símbolo do botão.
    pub fn symbol(self) -> &'static str {
        match self {
            Self::System => "◐",
            Self::Light => "☀",
            Self::Dark => "☾",
        }
    }

    /// Dica do botão.
    pub fn tooltip(self) -> &'static str {
        match self {
            Self::System => "Tema do sistema",
            Self::Light => "Tema claro",
            Self::Dark => "Tema escuro",
        }
    }

    /// A paleta é a escura, dado o que o sistema pede?
    pub fn is_dark(self, system_dark: bool) -> bool {
        match self {
            Self::System => system_dark,
            Self::Light => false,
            Self::Dark => true,
        }
    }

    /// A escolha guardada: `DRACMA_THEME`, senão o arquivo, senão o sistema.
    pub fn load() -> Self {
        env::var("DRACMA_THEME")
            .ok()
            .and_then(|value| Self::parse(&value))
            .or_else(|| {
                path()
                    .and_then(|path| fs::read_to_string(path).ok())
                    .and_then(|text| Self::parse(&text))
            })
            .unwrap_or(Self::System)
    }

    /// Guarda a escolha; falha de disco não é motivo para incomodar o usuário.
    pub fn save(self) {
        if let Some(path) = path() {
            if let Some(folder) = path.parent() {
                let _ = fs::create_dir_all(folder);
            }
            let _ = fs::write(path, self.name());
        }
    }
}

/// `$XDG_CONFIG_HOME/dracma/theme` ou `~/.config/dracma/theme`.
fn path() -> Option<PathBuf> {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("dracma").join("theme"))
}

/// As cores nomeadas que `style.css` usa.
///
/// Claro: verde-azulado do DRACMA web. Escuro: o azul-marinho do OpenBoard na janela e na barra lateral (que é transparente
/// sobre a janela); a página leva `card`. As cores `side_*` e `brand` são as da barra lateral, que difere entre os temas.
pub fn palette(dark: bool) -> &'static str {
    if dark {
        "@define-color bg #17335c; @define-color card #12284a; @define-color text #f5f5f7; @define-color muted #a9b8d0;\n\
         @define-color line #2a4573; @define-color accent #34d399; @define-color accent_hover #6ee7b7;\n\
         @define-color accent_text #06251c; @define-color soft #24467a; @define-color danger #ff8a80;\n\
         @define-color danger_soft #3b2431;\n\
         @define-color brand #f5f5f7; @define-color side_fg #f5f5f7; @define-color side_hover rgba(245,245,247,0.08);\n\
         @define-color side_sel_bg rgba(245,245,247,0.16); @define-color side_pill rgba(245,245,247,0.10);\n\
         @define-color side_btn_hover rgba(245,245,247,0.12);\n"
    } else {
        "@define-color bg #f3f6fa; @define-color card #ffffff; @define-color text #0f1b2d; @define-color muted #4b5a70;\n\
         @define-color line #e1e6ee; @define-color accent #0f766e; @define-color accent_hover #115e59;\n\
         @define-color accent_text #ffffff; @define-color soft #e8f5f3; @define-color danger #b42318;\n\
         @define-color danger_soft #fdecea;\n\
         @define-color brand #0f766e; @define-color side_fg #0f766e; @define-color side_hover rgba(15,118,110,0.08);\n\
         @define-color side_sel_bg #e8f5f3; @define-color side_pill #e8f5f3;\n\
         @define-color side_btn_hover #ffffff;\n"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_what_it_saves() {
        for theme in Theme::ALL {
            assert_eq!(Theme::parse(theme.name()), Some(theme));
        }
        assert_eq!(Theme::parse(" dark\n"), Some(Theme::Dark));
        assert_eq!(Theme::parse("roxo"), None);
    }

    #[test]
    fn system_follows_the_system_only() {
        assert!(Theme::System.is_dark(true) && !Theme::System.is_dark(false));
        assert!(!Theme::Light.is_dark(true) && Theme::Dark.is_dark(false));
    }

    #[test]
    fn palettes_define_every_color_the_style_uses() {
        let style = include_str!("style.css");
        for dark in [false, true] {
            let palette = palette(dark);
            for name in style.split('@').skip(1).map(|part| {
                part.split(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .next()
                    .unwrap_or("")
            }) {
                if name != "define" && !name.is_empty() {
                    assert!(
                        palette.contains(&format!("@define-color {name} ")),
                        "{name} (dark={dark})"
                    );
                }
            }
        }
    }
}
