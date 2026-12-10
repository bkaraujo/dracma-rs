//! Os documentos dos bancos lidos para a importação: um PDF vira linhas de células (`br_commons::pdf`), e o primeiro layout
//! que as conhece lê os movimentos; o CSV da Flash e as planilhas (XLS, XLSX) são lidos à parte. Cada layout é um leitor próprio, testado num texto feito
//! como o de um documento real; um layout que nenhum conhece é recusado, nunca lido por palpite. Sem `regex` (só `std`):
//! cada padrão do Java é um leitor pequeno aqui.

mod btg;
mod consolidated;
mod flash;
mod santander;
mod sheet;
mod sicoob;

pub(crate) use btg::BtgStatement;
pub(crate) use consolidated::SantanderConsolidated;
pub(crate) use flash::FlashCsv;
pub(crate) use santander::SantanderStatement;
pub(crate) use sheet::SheetStatement;
#[cfg(test)]
pub(crate) use sheet::tests as sheet_tests;
pub(crate) use sicoob::SicoobStatement;

use crate::domain::ParsedDocument;
use br_commons::chrono::Date;
use br_commons::money::MonetaryAmount;
use br_commons::pdf::PdfLine;

/// O layout do PDF de um banco: se conhece um documento, e os seus movimentos.
pub(crate) trait PdfLayout: Send + Sync {
    /// Se `lines`, as linhas de todas as páginas, são deste layout.
    fn accepts(&self, lines: &[PdfLine]) -> bool;

    /// O documento de `lines`; nenhum quando falta algo de que o layout precisa.
    fn parse(&self, lines: &[PdfLine]) -> Option<ParsedDocument>;
}

/// `text` com cada sequência de espaços (um sem quebra, um fino) feita um espaço comum, sem espaços nas pontas.
pub(crate) fn plain(text: &str) -> String {
    text.split(char::is_whitespace)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Se uma linha tem `text`.
pub(crate) fn has(lines: &[PdfLine], text: &str) -> bool {
    lines.iter().any(|line| line.text().contains(text))
}

/// O primeiro achado de `pattern` no texto (simples) de uma linha.
pub(crate) fn find<T>(lines: &[PdfLine], pattern: impl Fn(&str) -> Option<T>) -> Option<T> {
    lines.iter().find_map(|line| pattern(&plain(&line.text())))
}

/// O que vem depois de cada ocorrência de `literal` em `text`, para um padrão que começa por ele.
pub(crate) fn after<'a>(text: &'a str, literal: &'a str) -> impl Iterator<Item = &'a str> {
    text.match_indices(literal)
        .map(move |(at, _)| &text[at + literal.len()..])
}

/// As células de `line` que começam de `from` (inclusive) a `to` (exclusive), juntas por um espaço.
pub(crate) fn column(line: Option<&PdfLine>, from: i32, to: i32) -> String {
    let Some(line) = line else {
        return String::new();
    };
    join(
        line.cells
            .iter()
            .filter(|cell| cell.left >= from && cell.left < to)
            .map(|cell| cell.text.as_str()),
    )
}

/// Os quatro últimos dígitos de `number`, o final de uma conta.
pub(crate) fn end(number: &str) -> String {
    let digits: Vec<char> = number.chars().filter(char::is_ascii_digit).collect();
    digits[digits.len().saturating_sub(4)..].iter().collect()
}

/// As partes não vazias, separadas por um espaço, cada espaço dentro delas feito um.
pub(crate) fn join<'a>(parts: impl IntoIterator<Item = &'a str>) -> String {
    parts
        .into_iter()
        .map(plain)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Quantos dígitos ASCII `text` tem no começo, até `max`.
fn digits(text: &str, max: usize) -> usize {
    text.bytes()
        .take(max)
        .take_while(u8::is_ascii_digit)
        .count()
}

/// Um valor como os bancos o escrevem: `1.234,56`, com `R$` ou não, negativo com um `-` antes ou depois ou um `D` (débito)
/// depois; um `C` (crédito) ou um `*` depois não muda nada. Um espaço pode ser qualquer um. Nenhum quando não é um valor,
/// inteiro.
pub(crate) fn money(text: &str) -> Option<MonetaryAmount> {
    let text = plain(text);
    let mut rest = text.as_str();
    let minus = rest.starts_with('-');
    if minus {
        rest = rest[1..].trim_start();
    }
    if let Some(after) = rest.strip_prefix("R$") {
        rest = after.trim_start();
    }
    let lead = digits(rest, 3);
    if lead == 0 {
        return None;
    }
    let mut number: String = rest[..lead].to_owned();
    rest = &rest[lead..];
    while rest.starts_with('.') && digits(&rest[1..], 3) == 3 {
        number.push_str(&rest[1..4]);
        rest = &rest[4..];
    }
    let cents = rest.strip_prefix(',')?;
    if digits(cents, 2) != 2 {
        return None;
    }
    number.push_str(&cents[..2]);
    let suffix = cents[2..].trim_start();
    let negative = match suffix {
        "" | "C" | "*" => minus,
        "-" | "D" => true,
        _ => return None,
    };
    let value: i64 = number.parse().ok()?;
    Some(MonetaryAmount::cents(if negative { -value } else { value }))
}

/// `31/12/2026`, exatamente.
pub(crate) fn day(text: &str) -> Option<Date> {
    (text.len() == 10)
        .then(|| Date::parse_ddmmyyyy(text))
        .flatten()
}

/// Um `31/12/2026` no começo de `text`, e o resto.
pub(crate) fn day_at(text: &str) -> Option<(Date, &str)> {
    let head = text.get(..10)?;
    Some((day(head)?, &text[10..]))
}

/// `31/12`, do ano de `last`, o último dia do documento; depois dele, do ano anterior. 29/02 num ano comum é 28/02.
pub(crate) fn day_of_month(text: &str, last: Date) -> Option<Date> {
    if !is_day_of_month(text) {
        return None;
    }
    let day: u8 = text[..2].parse().ok()?;
    let month: u8 = text[3..].parse().ok()?;
    let at = |year: i32| {
        Date::new(year, month, day).or_else(|| {
            (month == 2 && day == 29)
                .then(|| Date::new(year, 2, 28))
                .flatten()
        })
    };
    let date = at(last.year())?;
    if date > last {
        at(last.year() - 1)
    } else {
        Some(date)
    }
}

/// Se `text` é `dd/MM` (só a forma).
pub(crate) fn is_day_of_month(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 5
        && bytes[2] == b'/'
        && [0, 1, 3, 4].iter().all(|&at| bytes[at].is_ascii_digit())
}

#[cfg(test)]
mod tests;
