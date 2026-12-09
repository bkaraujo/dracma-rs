//! Os idiomas da biblioteca (`br.commons.locale.l10n.L10N`): pt-BR (padrão) e en-US; qualquer outro vira en-US.

/// Idioma suportado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Locale {
    /// Português do Brasil.
    PtBr,
    /// Inglês dos Estados Unidos.
    EnUs,
}

/// Variável de ambiente com a etiqueta do idioma (`pt-BR`, `en-US`).
pub const LOCALE_VARIABLE: &str = "BR_COMMONS_LOCALE";

/// Todo idioma com `.properties`; um novo precisa de todos os arquivos.
pub const SUPPORTED: [Locale; 2] = [Locale::PtBr, Locale::EnUs];

impl Locale {
    /// A etiqueta (`pt-BR`).
    pub fn tag(self) -> &'static str {
        match self {
            Self::PtBr => "pt-BR",
            Self::EnUs => "en-US",
        }
    }

    /// O idioma suportado para `tag`: português vira pt-BR, qualquer outro en-US.
    pub fn from_tag(tag: &str) -> Self {
        let language = tag.trim().split(['-', '_']).next().unwrap_or_default();
        if language.eq_ignore_ascii_case("pt") {
            Self::PtBr
        } else {
            Self::EnUs
        }
    }

    /// O idioma do processo: [`LOCALE_VARIABLE`], padrão pt-BR.
    pub fn current() -> Self {
        Self::from_env(std::env::var(LOCALE_VARIABLE).ok().as_deref())
    }

    /// Como [`Locale::current`], com o valor da variável já lido.
    pub fn from_env(value: Option<&str>) -> Self {
        Self::from_tag(value.unwrap_or("pt-BR"))
    }
}

impl std::fmt::Display for Locale {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.tag())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portuguese_is_pt_br_and_anything_else_is_en_us() {
        assert_eq!(Locale::from_tag("pt"), Locale::PtBr);
        assert_eq!(Locale::from_tag("pt-PT"), Locale::PtBr);
        assert_eq!(Locale::from_tag("pt_BR"), Locale::PtBr);
        assert_eq!(Locale::from_tag("en-US"), Locale::EnUs);
        assert_eq!(Locale::from_tag("fr-FR"), Locale::EnUs);
        assert_eq!(Locale::from_tag(""), Locale::EnUs);
    }

    #[test]
    fn the_default_is_portuguese() {
        assert_eq!(Locale::from_env(None), Locale::PtBr);
        assert_eq!(Locale::from_env(Some(" en-US ")), Locale::EnUs);
        assert_eq!(Locale::from_env(Some("fr-FR")), Locale::EnUs);
    }
}
