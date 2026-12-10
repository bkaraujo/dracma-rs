//! Textos do pacote `messages` da aplicação (`br.commons.locale.i18n.I18N`), por chave e idioma.
//!
//! Um módulo mantém o próprio pacote [registrando](register) um prefixo de chave: as chaves que começam com ele
//! resolvem ali (vence o prefixo mais longo); as demais ficam em `messages`, que a biblioteca não traz (chave
//! desconhecida volta como está). O modelo é o de `String.format`: `%s`, `%d`, `%%`, `%n`, `%1$s` e `%,.2f`.

use super::bundle::parse_properties;
use super::formats::{Formats, Value};
use super::l10n::Locale;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, PoisonError, RwLock};

/// Os `.properties` de um pacote, por idioma.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Source {
    /// Conteúdo em pt-BR.
    pub pt_br: &'static str,
    /// Conteúdo em en-US.
    pub en_us: &'static str,
}

impl Source {
    fn of(self, locale: Locale) -> &'static str {
        match locale {
            Locale::PtBr => self.pt_br,
            Locale::EnUs => self.en_us,
        }
    }
}

type Entries = Arc<HashMap<String, String>>;

static REGISTRY: RwLock<Vec<(String, Source)>> = RwLock::new(Vec::new());
static PARSED: LazyLock<Mutex<HashMap<(usize, Locale), Entries>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// As chaves que começam com `prefix` resolvem em `source`.
pub fn register(prefix: &str, source: Source) {
    let mut registry = REGISTRY.write().unwrap_or_else(PoisonError::into_inner);
    registry.retain(|(existing, _)| existing != prefix);
    registry.push((prefix.to_owned(), source));
}

fn entries(key: &str, locale: Locale) -> Option<Entries> {
    let source = REGISTRY
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .filter(|(prefix, _)| key.starts_with(prefix.as_str()))
        .max_by_key(|(prefix, _)| prefix.len())
        .map(|(_, source)| source.of(locale))?;
    let mut parsed = PARSED.lock().unwrap_or_else(PoisonError::into_inner);
    Some(Arc::clone(
        parsed
            .entry((source.as_ptr() as usize, locale))
            .or_insert_with(|| Arc::new(parse_properties(source))),
    ))
}

/// O texto de `key` no idioma do processo.
pub fn of(key: &str, args: &[Value]) -> String {
    of_in(key, Locale::current(), args)
}

/// O texto de `key` em `locale`; sem a chave, o próprio `key` (formatado, se houver argumentos).
pub fn of_in(key: &str, locale: Locale, args: &[Value]) -> String {
    let pattern = entries(key, locale).and_then(|entries| entries.get(key).cloned());
    match pattern {
        Some(pattern) if args.is_empty() => pattern,
        Some(pattern) => format_pattern(&pattern, locale, args),
        None if args.is_empty() => key.to_owned(),
        None => format_pattern(key, locale, args),
    }
}

/// `String.format` mínimo: `%s`, `%d`, `%n`, `%%`, `%N$s` e `%,.Nf` (decimal com `N` casas; `,` agrupa os milhares).
fn format_pattern(pattern: &str, locale: Locale, args: &[Value]) -> String {
    let formats = Formats::new(locale);
    let mut result = String::with_capacity(pattern.len() + 16);
    let mut next = 0;
    let mut chars = pattern.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            result.push(c);
            continue;
        }
        let mut digits = String::new();
        while let Some(d) = chars.next_if(char::is_ascii_digit) {
            digits.push(d);
        }
        let positional = chars.next_if_eq(&'$').is_some() && !digits.is_empty();
        let grouped = chars.next_if_eq(&',').is_some();
        let mut precision = None;
        if chars.next_if_eq(&'.').is_some() {
            let mut places = String::new();
            while let Some(d) = chars.next_if(char::is_ascii_digit) {
                places.push(d);
            }
            precision = places.parse::<usize>().ok();
        }
        match chars.next() {
            Some('f') => {
                let index = if positional {
                    digits.parse::<usize>().unwrap_or(1).saturating_sub(1)
                } else {
                    next += 1;
                    next - 1
                };
                if let Some(value) = args.get(index) {
                    result.push_str(&formats.fixed(value, precision.unwrap_or(6), grouped));
                }
            }
            Some('%') => result.push('%'),
            Some('n') => result.push('\n'),
            Some('s' | 'd') => {
                let index = if positional {
                    digits.parse::<usize>().unwrap_or(1).saturating_sub(1)
                } else {
                    next += 1;
                    next - 1
                };
                if let Some(value) = args.get(index) {
                    result.push_str(&formats.argument(value));
                }
            }
            Some(other) => {
                result.push('%');
                result.push_str(&digits);
                result.push(other);
            }
            None => result.push('%'),
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST: Source = Source {
        pt_br: include_str!("fixtures/test_pt_BR.properties"),
        en_us: "",
    };

    #[test]
    fn registered_prefix_resolves_in_its_bundle() {
        register("apostrophe", TEST);
        assert_eq!(of_in("apostrophe", Locale::PtBr, &[]), "D'Ávila d'água");
    }

    #[test]
    fn unknown_key_returns_the_key_formatted() {
        assert_eq!(
            of_in("i18n.test.unknown %s", Locale::PtBr, &[Value::Int(7)]),
            "i18n.test.unknown 7"
        );
        assert_eq!(
            of_in("i18n.test.unknown", Locale::PtBr, &[]),
            "i18n.test.unknown"
        );
    }

    #[test]
    fn longest_prefix_wins_and_patterns_take_arguments() {
        register(
            "fmt.",
            Source {
                pt_br: "fmt.a=A %s",
                en_us: "",
            },
        );
        register(
            "fmt.deep.",
            Source {
                pt_br: "fmt.deep.a=B %2$s %1$s 100%%",
                en_us: "",
            },
        );
        assert_eq!(of_in("fmt.a", Locale::PtBr, &["x".into()]), "A x");
        assert_eq!(
            of_in("fmt.deep.a", Locale::PtBr, &["x".into(), Value::Int(1500)]),
            "B 1.500 x 100%"
        );
    }

    #[test]
    fn a_fixed_decimal_takes_its_places_and_groups_when_asked() {
        let decimal = |text: &str| Value::Str(text.to_owned());
        assert_eq!(
            format_pattern("R$ %,.2f", Locale::PtBr, &[decimal("9999999999.99")]),
            "R$ 9.999.999.999,99"
        );
        assert_eq!(
            format_pattern("$%,.2f", Locale::EnUs, &[decimal("1234.5")]),
            "$1,234.50"
        );
        assert_eq!(
            format_pattern(
                "%.1f|%.0f",
                Locale::PtBr,
                &[decimal("-1234.56"), Value::Int(7)]
            ),
            "-1234,6|7"
        );
    }
}
