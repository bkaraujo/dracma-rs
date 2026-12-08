//! Valores lidos de texto digitado (`br.commons.money.MonetaryParser`).

use super::{MonetaryAmount, MoneyError};

/// Separadores monetários de um idioma (o Java lia de `DecimalFormatSymbols`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Separators {
    /// Separador de milhar.
    pub grouping: char,
    /// Separador decimal.
    pub decimal: char,
    /// Símbolo da moeda, ignorado na leitura.
    pub currency: &'static str,
}

impl Separators {
    /// pt-BR: `R$ 1.234,56`.
    pub const PT_BR: Separators = Separators {
        grouping: '.',
        decimal: ',',
        currency: "R$",
    };
    /// en-US: `$1,234.56`.
    pub const EN_US: Separators = Separators {
        grouping: ',',
        decimal: '.',
        currency: "$",
    };
}

fn digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

fn unsigned(text: &str) -> &str {
    text.strip_prefix('-').unwrap_or(text)
}

/// `-?\d+`
fn integer(text: &str) -> bool {
    digits(unsigned(text))
}

/// `-?[1-9]\d{0,2}(G\d{3})+`
fn groups(text: &str, grouping: char) -> bool {
    let mut parts = unsigned(text).split(grouping);
    let first = parts.next().unwrap_or_default();
    let mut rest = parts.peekable();
    (1..=3).contains(&first.len())
        && digits(first)
        && !first.starts_with('0')
        && rest.peek().is_some()
        && rest.all(|part| part.len() == 3 && digits(part))
}

/// `-?\d{1,15}(\.\d+)?`
fn plain_decimal(text: &str) -> bool {
    let (whole, fraction) = unsigned(text)
        .split_once('.')
        .map_or((unsigned(text), None), |(w, f)| (w, Some(f)));
    (1..=15).contains(&whole.len()) && digits(whole) && fraction.is_none_or(digits)
}

/// O texto como decimal com ponto; sem o separador decimal, o de milhar ainda marca milhares quando forma grupos
/// de três depois de um dígito diferente de zero, e as casas decimais nos outros casos (`1234.5`, `0.500`).
fn plain(text: &str, separators: &Separators) -> String {
    let (grouping, decimal) = (separators.grouping, separators.decimal);
    if let Some((whole, fraction)) = text.split_once(decimal) {
        let valid = (integer(whole) || groups(whole, grouping)) && digits(fraction);
        return if valid {
            format!("{}.{fraction}", whole.replace(grouping, ""))
        } else {
            text.to_owned()
        };
    }
    if groups(text, grouping) {
        text.replace(grouping, "")
    } else {
        text.replace(grouping, ".")
    }
}

/// O valor em reais de um texto digitado com `separators` (`1.234,56` em pt-BR); grupos fora do lugar são falha.
pub fn parse(text: &str, separators: &Separators) -> Result<MonetaryAmount, MoneyError> {
    let cleaned = text.replace(separators.currency, "");
    let plain = plain(cleaned.trim(), separators);
    if !plain_decimal(&plain) {
        return Err(MoneyError::Invalid(text.to_owned()));
    }
    MonetaryAmount::of(&plain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_what_the_screen_sends() {
        for (text, cents) in [
            ("1.234,56", 123_456),
            ("1234,56", 123_456),
            ("1234.5", 123_450),
            ("1.234", 123_400),
            ("-10,00", -1000),
            ("R$ 2,50", 250),
            ("0.500", 50),
            ("1.234.567,89", 123_456_789),
        ] {
            assert_eq!(
                parse(text, &Separators::PT_BR),
                Ok(MonetaryAmount::cents(cents)),
                "{text}"
            );
        }
    }

    #[test]
    fn refuses_what_is_not_an_amount() {
        for text in [
            "",
            "abc",
            "1,234",
            "1.23.4",
            "1.2.3,00",
            "1.234,5.6",
            "0.500,00",
            "12.34,56",
        ] {
            assert!(parse(text, &Separators::PT_BR).is_err(), "{text}");
        }
    }

    #[test]
    fn reads_the_separators_of_the_locale() {
        assert_eq!(
            parse("1,000.00", &Separators::EN_US),
            Ok(MonetaryAmount::cents(100_000))
        );
        assert!(parse("1.234,56", &Separators::EN_US).is_err());
    }
}
