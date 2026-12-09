//! Pacote de mensagens tipado (`br.commons.locale.i18n.Bundles`).
//!
//! No Java, uma interface declara um método por chave e um `Proxy` resolve. Aqui a lista de [`Message`] faz o papel
//! da interface: [`Bundle::of`] a confere com o `.properties` e recusa um pacote incompleto. Os parâmetros entram
//! por nome (`{confirmedOn}`) e são formatados pelo tipo ([`Value`]) no idioma do pacote. A substituição é nossa,
//! não de `MessageFormat`: o apóstrofo não precisa de escape, e um valor que contém `{outro}` entra como está,
//! nunca é substituído de novo. Uma mensagem de um só parâmetro enumerado lê a chave `<nome>_<CONSTANTE>`.

use super::formats::{Formats, Value};
use super::l10n::Locale;
use super::text::Text;
use std::collections::{HashMap, HashSet};
use std::fmt;

/// Declaração de uma mensagem do pacote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Message {
    /// A chave (nome do "método").
    pub name: &'static str,
    /// Nomes dos parâmetros, na ordem em que a chamada os passa.
    pub params: &'static [&'static str],
    /// Constantes de um parâmetro enumerado; vazio se a mensagem é comum.
    pub variants: &'static [&'static str],
}

impl Message {
    /// Mensagem com parâmetros nomeados.
    pub const fn new(name: &'static str, params: &'static [&'static str]) -> Self {
        Self {
            name,
            params,
            variants: &[],
        }
    }

    /// Mensagem que depende de uma constante: chaves `<nome>_<CONSTANTE>`.
    pub const fn variants(name: &'static str, variants: &'static [&'static str]) -> Self {
        Self {
            name,
            params: &[],
            variants,
        }
    }
}

/// O pacote não bate com a lista de mensagens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncompleteBundle {
    /// Nome do pacote.
    pub name: String,
    /// Idioma.
    pub locale: Locale,
    /// Problemas encontrados.
    pub problems: Vec<String>,
}

impl fmt::Display for IncompleteBundle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Texto literal de propósito: `Errors` é um pacote; traduzir isto recursaria se o dele estivesse quebrado.
        write!(
            f,
            "Bundle {} for {} is incomplete: {:?}",
            self.name, self.locale, self.problems
        )
    }
}

impl std::error::Error for IncompleteBundle {}

/// Pares `chave=valor` de um `.properties`.
///
/// Aceita `#` e `!` como comentário, `=` e `:` como separador, e os escapes `\\`, `\n`, `\t` e `\uXXXX`.
pub fn parse_properties(source: &str) -> HashMap<String, String> {
    let mut entries = HashMap::new();
    for line in source.lines() {
        let line = line.trim_start();
        if line.is_empty() || line.starts_with('#') || line.starts_with('!') {
            continue;
        }
        let Some(at) = line.find(['=', ':']) else {
            continue;
        };
        entries.insert(
            unescape(line[..at].trim_end()),
            unescape(line[at + 1..].trim_start()),
        );
    }
    entries
}

fn unescape(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            result.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => result.push('\n'),
            Some('t') => result.push('\t'),
            Some('u') => {
                let code: String = chars.by_ref().take(4).collect();
                match u32::from_str_radix(&code, 16).ok().and_then(char::from_u32) {
                    Some(decoded) => result.push(decoded),
                    None => {
                        result.push_str("\\u");
                        result.push_str(&code);
                    }
                }
            }
            Some(other) => result.push(other),
            None => result.push('\\'),
        }
    }
    result
}

/// Os `{nome}` de um modelo, em ordem.
fn placeholders(template: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        match after.find('}') {
            Some(close)
                if close > 0
                    && after[..close]
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_') =>
            {
                names.push(&after[..close]);
                rest = &after[close + 1..];
            }
            _ => rest = after,
        }
    }
    names
}

/// Um pacote de mensagens conferido, em um idioma.
#[derive(Debug, Clone)]
pub struct Bundle {
    name: String,
    entries: HashMap<String, String>,
    spec: &'static [Message],
    formats: Formats,
}

impl Bundle {
    /// Confere `source` com `spec` e cria o pacote; um pacote incompleto é recusado.
    pub fn of(
        name: &str,
        spec: &'static [Message],
        source: &str,
        locale: Locale,
    ) -> Result<Self, IncompleteBundle> {
        let bundle = Self {
            name: name.to_owned(),
            entries: parse_properties(source),
            spec,
            formats: Formats::new(locale),
        };
        let problems = bundle.problems();
        if problems.is_empty() {
            Ok(bundle)
        } else {
            Err(IncompleteBundle {
                name: name.to_owned(),
                locale,
                problems,
            })
        }
    }

    /// Problemas de `source` frente a `spec`: chave faltando, placeholder sem parâmetro, chave órfã.
    pub fn check(spec: &[Message], source: &str) -> Vec<String> {
        problems_of(spec, &parse_properties(source))
    }

    fn problems(&self) -> Vec<String> {
        problems_of(self.spec, &self.entries)
    }

    /// O idioma.
    pub fn locale(&self) -> Locale {
        self.formats.locale()
    }

    /// O nome do pacote.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// A mensagem `name` com `args` na ordem dos parâmetros declarados.
    ///
    /// Nome fora da lista devolve o próprio nome; o pacote já foi conferido, então só um erro de digitação chega aqui.
    pub fn message(&self, name: &str, args: &[Value]) -> Text {
        let Some(message) = self.spec.iter().find(|message| message.name == name) else {
            return Text::message(name);
        };
        let template = self.entries.get(name).map_or(name, String::as_str);
        Text::message(self.substitute(template, message.params, args))
    }

    /// A mensagem `name` para a constante `variant` (chave `<name>_<variant>`).
    pub fn variant(&self, name: &str, variant: &str) -> Text {
        let key = format!("{name}_{variant}");
        Text::message(self.entries.get(&key).cloned().unwrap_or(key))
    }

    /// Uma passada: um valor que contém `{outro}` entra como está. Placeholder sem parâmetro fica no texto.
    fn substitute(&self, template: &str, params: &[&str], args: &[Value]) -> String {
        let mut result = String::with_capacity(template.len() + 16);
        let mut rest = template;
        while let Some(open) = rest.find('{') {
            result.push_str(&rest[..open]);
            let after = &rest[open + 1..];
            let replaced = after.find('}').and_then(|close| {
                let name = &after[..close];
                let at = params.iter().position(|param| *param == name)?;
                let value = args
                    .get(at)
                    .map_or_else(String::new, |v| self.formats.argument(v));
                Some((value, close))
            });
            match replaced {
                Some((value, close)) => {
                    result.push_str(&value);
                    rest = &after[close + 1..];
                }
                None => {
                    result.push('{');
                    rest = after;
                }
            }
        }
        result.push_str(rest);
        result
    }
}

fn problems_of(spec: &[Message], entries: &HashMap<String, String>) -> Vec<String> {
    let mut problems = Vec::new();
    let mut used = HashSet::new();
    for message in spec {
        if message.variants.is_empty() {
            match entries.get(message.name) {
                Some(template) => {
                    used.insert(message.name.to_owned());
                    for name in placeholders(template) {
                        if !message.params.contains(&name) {
                            problems
                                .push(format!("{}: {{{name}}} is not a parameter", message.name));
                        }
                    }
                }
                None => problems.push(format!("missing key {}", message.name)),
            }
        } else {
            for variant in message.variants {
                let key = format!("{}_{variant}", message.name);
                if !entries.contains_key(&key) {
                    problems.push(format!("missing key {key}"));
                }
                used.insert(key);
            }
        }
    }
    let mut orphans: Vec<_> = entries.keys().filter(|key| !used.contains(*key)).collect();
    orphans.sort();
    problems.extend(orphans.into_iter().map(|key| format!("orphan key {key}")));
    problems
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chrono::{Date, YearMonth};
    use crate::money::MonetaryAmount;

    static TEST_SPEC: &[Message] = &[
        Message::new("greeting", &["name", "day"]),
        Message::new("importAlreadyImported", &["confirmedOn"]),
        Message::new("total", &["amount", "month", "count"]),
        Message::new("apostrophe", &[]),
        Message::variants("color", &["RED", "GREEN"]),
    ];
    static BROKEN_SPEC: &[Message] = &[
        Message::new("greeting", &["name"]),
        Message::new("missing", &[]),
    ];

    const TEST: &str = include_str!("fixtures/test_pt_BR.properties");
    const BROKEN: &str = include_str!("fixtures/broken_pt_BR.properties");

    fn bundle() -> Bundle {
        Bundle::of("messages/test", TEST_SPEC, TEST, Locale::PtBr).unwrap()
    }

    fn day() -> Value {
        Value::Date(Date::new(2026, 9, 30).unwrap())
    }

    #[test]
    fn substitutes_parameters_by_name_and_formats_by_type() {
        let text = bundle().message("greeting", &["Maria".into(), day()]);
        assert_eq!(text.value(), "Olá, Maria! Hoje é 30/09/2026.");
        assert!(!text.is_data());
    }

    #[test]
    fn formats_money_month_and_numbers() {
        let text = bundle().message(
            "total",
            &[
                MonetaryAmount::cents(123_456).into(),
                YearMonth::new(2026, 9).unwrap().into(),
                1200.into(),
            ],
        );
        assert_eq!(
            text.value(),
            "Total de R$\u{a0}1.234,56 em setembro de 2026 (1.200 itens)"
        );
    }

    #[test]
    fn keeps_the_apostrophe_as_written() {
        assert_eq!(
            bundle().message("apostrophe", &[]).value(),
            "D'Ávila d'água"
        );
    }

    #[test]
    fn reads_enum_labels_from_name_and_constant() {
        assert_eq!(bundle().variant("color", "RED").value(), "Vermelho");
        assert_eq!(bundle().variant("color", "GREEN").value(), "Verde");
    }

    #[test]
    fn complete_bundle_has_no_problems() {
        assert_eq!(Bundle::check(TEST_SPEC, TEST), Vec::<String>::new());
        assert_eq!(bundle().locale(), Locale::PtBr);
        assert_eq!(bundle().name(), "messages/test");
    }

    #[test]
    fn reports_every_problem_of_an_incomplete_bundle() {
        let problems = Bundle::check(BROKEN_SPEC, BROKEN);
        assert!(
            problems.contains(&"greeting: {nome} is not a parameter".to_owned()),
            "{problems:?}"
        );
        assert!(
            problems.contains(&"missing key missing".to_owned()),
            "{problems:?}"
        );
        assert!(
            problems.contains(&"orphan key orphan".to_owned()),
            "{problems:?}"
        );
    }

    #[test]
    fn refuses_to_create_an_incomplete_bundle() {
        let error = Bundle::of("messages/broken", BROKEN_SPEC, BROKEN, Locale::PtBr).unwrap_err();
        assert!(error.to_string().contains("is incomplete"), "{error}");
        assert_eq!(error.problems.len(), 3);
    }

    /// Regressão (C14): um valor que continha outro placeholder era substituído de novo.
    #[test]
    fn values_are_not_substituted_again() {
        assert_eq!(
            bundle()
                .message("greeting", &["{day}".into(), day()])
                .value(),
            "Olá, {day}! Hoje é 30/09/2026."
        );
        assert_eq!(
            bundle()
                .message("greeting", &["$1 \\".into(), day()])
                .value(),
            "Olá, $1 \\! Hoje é 30/09/2026."
        );
    }

    #[test]
    fn properties_parsing() {
        let parsed =
            parse_properties("# c\n! c\n\na = 1\nb:2\nc=x\\\\y\\u00e1\\n\nsem separador\n");
        assert_eq!(parsed["a"], "1");
        assert_eq!(parsed["b"], "2");
        assert_eq!(parsed["c"], "x\\yá\n");
        assert_eq!(parsed.len(), 3);
    }
}
