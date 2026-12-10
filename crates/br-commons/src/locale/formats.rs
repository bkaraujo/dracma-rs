//! Formatação por idioma (`br.commons.locale.i18n.Formats`), sem `java.text`: as regras de pt-BR e en-US estão
//! nas tabelas abaixo. Dinheiro sai na própria moeda, com os símbolos e o agrupamento do idioma.
//! Em pt-BR: `R$ 1.234,56` (espaço sem quebra), `30/09/2026`, `setembro de 2026`, `82%`.

use super::l10n::Locale;
use super::text::Text;
use crate::chrono::{Date, YearMonth};
use crate::money::{Currency, MonetaryAmount};

const NBSP: char = '\u{a0}';

const MONTHS_PT: [&str; 12] = [
    "janeiro",
    "fevereiro",
    "março",
    "abril",
    "maio",
    "junho",
    "julho",
    "agosto",
    "setembro",
    "outubro",
    "novembro",
    "dezembro",
];
const MONTHS_EN: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const SHORT_PT: [&str; 12] = [
    "jan.", "fev.", "mar.", "abr.", "mai.", "jun.", "jul.", "ago.", "set.", "out.", "nov.", "dez.",
];
const SHORT_EN: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Argumento de uma mensagem, formatado pelo tipo (`Formats::argument`).
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// Texto já pronto (de outro pacote de mensagens, ou dado).
    Text(Text),
    /// Texto cru, sem formatação (números que não levam separador de milhar, causas de erro).
    Str(String),
    /// Inteiro, com separador de milhar.
    Int(i64),
    /// Decimal, com separador de milhar e até 3 casas.
    Float(f64),
    /// Dinheiro, na própria moeda.
    Money(MonetaryAmount),
    /// Data completa.
    Date(Date),
    /// Dia e mês curto.
    DayMonth(Date),
    /// Mês por extenso e ano.
    Month(YearMonth),
}

impl From<Text> for Value {
    fn from(value: Text) -> Self {
        Self::Text(value)
    }
}
impl From<&str> for Value {
    fn from(value: &str) -> Self {
        Self::Str(value.to_owned())
    }
}
impl From<String> for Value {
    fn from(value: String) -> Self {
        Self::Str(value)
    }
}
impl From<i64> for Value {
    fn from(value: i64) -> Self {
        Self::Int(value)
    }
}
impl From<i32> for Value {
    fn from(value: i32) -> Self {
        Self::Int(i64::from(value))
    }
}
impl From<f64> for Value {
    fn from(value: f64) -> Self {
        Self::Float(value)
    }
}
impl From<MonetaryAmount> for Value {
    fn from(value: MonetaryAmount) -> Self {
        Self::Money(value)
    }
}
impl From<Date> for Value {
    fn from(value: Date) -> Self {
        Self::Date(value)
    }
}
impl From<YearMonth> for Value {
    fn from(value: YearMonth) -> Self {
        Self::Month(value)
    }
}

/// Formatação em um idioma.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Formats {
    locale: Locale,
}

impl Formats {
    /// Formatos de `locale`.
    pub fn new(locale: Locale) -> Self {
        Self { locale }
    }

    /// O idioma.
    pub fn locale(self) -> Locale {
        self.locale
    }

    fn separators(self) -> (char, char) {
        match self.locale {
            Locale::PtBr => ('.', ','),
            Locale::EnUs => (',', '.'),
        }
    }

    fn group(self, digits: &str) -> String {
        let (group, _) = self.separators();
        let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
        for (i, c) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i).is_multiple_of(3) {
                grouped.push(group);
            }
            grouped.push(c);
        }
        grouped
    }

    fn symbol(self, currency: Currency) -> &'static str {
        match (self.locale, currency.code()) {
            (_, "BRL") => "R$",
            (Locale::PtBr, "USD") => "US$",
            (Locale::EnUs, "USD") => "$",
            (_, "EUR") => "€",
            (_, "GBP") => "£",
            (Locale::PtBr, "JPY") => "JP¥",
            (Locale::EnUs, "JPY") => "¥",
            (_, code) => code_symbol(code),
        }
    }

    /// `amount` na própria moeda, do jeito do idioma (`R$ 1.234,56`, `-$12.30`).
    pub fn money(self, amount: MonetaryAmount) -> String {
        let plain = amount.plain();
        let (sign, plain) = plain
            .strip_prefix('-')
            .map_or(("", plain.as_str()), |p| ("-", p));
        let (whole, fraction) = plain.split_once('.').unwrap_or((plain, ""));
        let (_, decimal) = self.separators();
        let mut number = self.group(whole);
        if !fraction.is_empty() {
            number.push(decimal);
            number.push_str(fraction);
        }
        let symbol = self.symbol(amount.currency());
        match self.locale {
            Locale::PtBr => format!("{sign}{symbol}{NBSP}{number}"),
            Locale::EnUs => format!("{sign}{symbol}{number}"),
        }
    }

    fn decimal(self, value: f64, max_fraction: usize) -> String {
        let (_, decimal) = self.separators();
        let sign = if value < 0.0 { "-" } else { "" };
        let text = format!("{:.max_fraction$}", value.abs());
        let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
        let fraction = fraction.trim_end_matches('0');
        let mut number = self.group(whole);
        if !fraction.is_empty() {
            number.push(decimal);
            number.push_str(fraction);
        }
        format!("{sign}{number}")
    }

    /// Inteiro com separador de milhar.
    pub fn integer(self, value: i64) -> String {
        let sign = if value < 0 { "-" } else { "" };
        format!("{sign}{}", self.group(&value.unsigned_abs().to_string()))
    }

    /// Decimal com separador de milhar e até 3 casas.
    pub fn number(self, value: f64) -> String {
        self.decimal(value, 3)
    }

    /// Uma fração (0,82) como porcentagem (82%), com no máximo uma casa decimal.
    pub fn percent(self, share: f64) -> String {
        format!("{}%", self.decimal(share * 100.0, 1))
    }

    /// Dia, mês e ano: `30/09/2026` ou `9/30/2026`.
    pub fn day_month_year(self, date: Date) -> String {
        match self.locale {
            Locale::PtBr => format!("{:02}/{:02}/{}", date.day(), date.month(), date.year()),
            Locale::EnUs => format!("{}/{}/{}", date.month(), date.day(), date.year()),
        }
    }

    /// `setembro de 2026` ou `September 2026`.
    pub fn month_long(self, month: YearMonth) -> String {
        let i = usize::from(month.month() - 1);
        match self.locale {
            Locale::PtBr => format!("{} de {}", MONTHS_PT[i], month.year()),
            Locale::EnUs => format!("{} {}", MONTHS_EN[i], month.year()),
        }
    }

    /// `set. de 2026` ou `Sep 2026`.
    pub fn month_short(self, month: YearMonth) -> String {
        let i = usize::from(month.month() - 1);
        match self.locale {
            Locale::PtBr => format!("{} de {}", SHORT_PT[i], month.year()),
            Locale::EnUs => format!("{} {}", SHORT_EN[i], month.year()),
        }
    }

    /// Dia (2 dígitos) e mês curto, a data de uma linha de extrato: `12 de set.` ou `Sep 12`.
    pub fn day_month(self, date: Date) -> String {
        let i = usize::from(date.month() - 1);
        match self.locale {
            Locale::PtBr => format!("{:02} de {}", date.day(), SHORT_PT[i]),
            Locale::EnUs => format!("{} {:02}", SHORT_EN[i], date.day()),
        }
    }

    /// O nome do mês, com inicial maiúscula (`Setembro`), para seletores.
    pub fn month_name(self, month: u8) -> String {
        let names = match self.locale {
            Locale::PtBr => &MONTHS_PT,
            Locale::EnUs => &MONTHS_EN,
        };
        let name = names[usize::from(month.clamp(1, 12) - 1)];
        let mut chars = name.chars();
        chars
            .next()
            .map(|first| first.to_uppercase().chain(chars).collect())
            .unwrap_or_default()
    }

    /// `value` com `places` casas, arredondado meio para cima, e com o separador de milhar quando `grouped` (o `%,.2f`
    /// do `String.format`). Texto que não é decimal sai como está.
    pub fn fixed(self, value: &Value, places: usize, grouped: bool) -> String {
        let plain = match value {
            Value::Str(text) => text.trim().to_owned(),
            Value::Int(value) => value.to_string(),
            Value::Float(value) => format!("{value:.places$}"),
            Value::Money(amount) => amount.plain(),
            other => return self.argument(other),
        };
        let Some((negative, whole, fraction)) = rounded(&plain, places) else {
            return plain;
        };
        let (_, decimal) = self.separators();
        let mut number = if grouped { self.group(&whole) } else { whole };
        if places > 0 {
            number.push(decimal);
            number.push_str(&fraction);
        }
        let zero = number.bytes().all(|b| !(b'1'..=b'9').contains(&b));
        if negative && !zero {
            number.insert(0, '-');
        }
        number
    }

    /// Formatação padrão de um argumento de mensagem, pelo tipo.
    pub fn argument(self, value: &Value) -> String {
        match value {
            Value::Text(text) => text.value().to_owned(),
            Value::Str(text) => text.clone(),
            Value::Int(value) => self.integer(*value),
            Value::Float(value) => self.number(*value),
            Value::Money(amount) => self.money(*amount),
            Value::Date(date) => self.day_month_year(*date),
            Value::DayMonth(date) => self.day_month(*date),
            Value::Month(month) => self.month_long(*month),
        }
    }
}

/// As partes de um decimal (`-12.345`) com `places` casas, arredondado meio para cima: sinal, inteiro e fração.
fn rounded(text: &str, places: usize) -> Option<(bool, String, String)> {
    let (negative, digits) = text
        .strip_prefix('-')
        .map_or((false, text), |rest| (true, rest));
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    let decimal = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
    if whole.is_empty() || !decimal(whole) || !decimal(fraction) {
        return None;
    }
    let mut kept: Vec<u8> = whole.bytes().collect();
    let mut tail: Vec<u8> = fraction.bytes().collect();
    tail.resize(tail.len().max(places + 1), b'0');
    let up = tail[places] >= b'5';
    kept.extend_from_slice(&tail[..places]);
    if up {
        let mut index = kept.len();
        loop {
            if index == 0 {
                kept.insert(0, b'1');
                break;
            }
            index -= 1;
            if kept[index] == b'9' {
                kept[index] = b'0';
            } else {
                kept[index] += 1;
                break;
            }
        }
    }
    let split = kept.len() - places;
    let text = String::from_utf8(kept).ok()?;
    let (whole, fraction) = text.split_at(split);
    let whole = whole.trim_start_matches('0');
    Some((
        negative,
        if whole.is_empty() { "0" } else { whole }.to_owned(),
        fraction.to_owned(),
    ))
}

/// Moeda sem símbolo próprio: o código.
fn code_symbol(code: &'static str) -> &'static str {
    code
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt() -> Formats {
        Formats::new(Locale::PtBr)
    }

    fn date(y: i32, m: u8, d: u8) -> Date {
        Date::new(y, m, d).unwrap()
    }

    fn month(y: i32, m: u8) -> YearMonth {
        YearMonth::new(y, m).unwrap()
    }

    #[test]
    fn data_text_keeps_the_value_and_its_kind() {
        let data = Text::data("PADARIA");
        assert!(data.is_data());
        assert_eq!(data.value(), "PADARIA");
        assert_eq!(data.to_string(), "PADARIA");
        assert_eq!(Text::data("PADARIA"), data);
        assert_ne!(Text::message("PADARIA"), data);
    }

    #[test]
    fn formats_in_the_locale() {
        let f = pt();
        assert_eq!(f.money(MonetaryAmount::cents(123_456)), "R$\u{a0}1.234,56");
        assert_eq!(f.money(MonetaryAmount::cents(-1_230)), "-R$\u{a0}12,30");
        assert_eq!(f.percent(0.82), "82%");
        assert_eq!(f.percent(0.125), "12,5%");
        assert_eq!(f.day_month_year(date(2026, 9, 30)), "30/09/2026");
        assert_eq!(f.month_long(month(2026, 9)), "setembro de 2026");
        assert_eq!(f.month_short(month(2026, 9)), "set. de 2026");
        assert_eq!(f.day_month(date(2026, 9, 2)), "02 de set.");
        assert_eq!(f.number(1234.5), "1.234,5");
        assert_eq!(f.month_name(9), "Setembro");
        assert_eq!(f.locale(), Locale::PtBr);
    }

    #[test]
    fn formats_in_english() {
        let f = Formats::new(Locale::EnUs);
        assert_eq!(f.money(MonetaryAmount::cents(123_456)), "R$1,234.56");
        assert_eq!(f.day_month_year(date(2026, 9, 30)), "9/30/2026");
        assert_eq!(f.month_long(month(2026, 9)), "September 2026");
        assert_eq!(f.number(1234.5), "1,234.5");
        assert_eq!(f.integer(-1_200), "-1,200");
    }

    /// A moeda vem do valor: dólar em pt-BR continua dólar, escrito do jeito pt-BR.
    #[test]
    fn formats_money_in_its_own_currency() {
        let dollars = MonetaryAmount::of_in("1234.5", Currency::USD).unwrap();
        let written = pt().argument(&Value::Money(dollars));
        assert!(
            written.starts_with("US$") && written.ends_with("1.234,50"),
            "{written}"
        );
        let en = Formats::new(Locale::EnUs).money(dollars);
        assert_eq!(en, "$1,234.50");
        assert_eq!(
            pt().argument(&Value::Money(MonetaryAmount::cents(1_000))),
            pt().money(MonetaryAmount::cents(1_000))
        );
    }

    #[test]
    fn formats_arguments_by_type() {
        let f = pt();
        assert_eq!(f.argument(&Value::Text(Text::data("x"))), "x");
        assert_eq!(f.argument(&Value::Str("8080".into())), "8080");
        assert_eq!(f.argument(&Value::Int(7)), "7");
        assert_eq!(f.argument(&Value::Int(1200)), "1.200");
        assert_eq!(f.argument(&Value::Date(date(2026, 9, 30))), "30/09/2026");
        assert_eq!(
            f.argument(&Value::Month(month(2026, 9))),
            "setembro de 2026"
        );
    }
}
