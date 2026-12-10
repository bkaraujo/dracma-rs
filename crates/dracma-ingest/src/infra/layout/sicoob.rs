//! O extrato da conta corrente do Sicoob (SISBR, `SicoobStatement`): sob "HISTÓRICO DE MOVIMENTAÇÃO", uma linha por
//! movimento, com o dia (`dd/MM`), o histórico e o valor, e sob ela as linhas que dizem mais (quem pagou, quem recebeu); o
//! valor e o seu sinal podem cair em linhas próprias. "SALDO ANTERIOR" é o saldo inicial, o último "SALDO DO DIA" o final.

use super::{
    PdfLayout, after, column, day_at, day_of_month, end, find, has, is_day_of_month, join, money,
};
use crate::domain::{DocumentKind, Issuer, ParsedDocument, ParsedLine};
use br_commons::chrono::Date;
use br_commons::money::MonetaryAmount;
use br_commons::pdf::PdfLine;

const START: &str = "HISTÓRICO DE MOVIMENTAÇÃO";
const END: &str = "RESUMO";
const HEADER: &str = "DATA";
const OPENING: &str = "SALDO ANTERIOR";
const DAILY: &str = "SALDO DO DIA";
const BLOCKED: &str = "SALDO BLOQ";
/// Onde começam o histórico e o valor.
const HISTORY: i32 = 145;
const VALUE: i32 = 400;

/// O layout.
pub(crate) struct SicoobStatement;

impl PdfLayout for SicoobStatement {
    fn accepts(&self, lines: &[PdfLine]) -> bool {
        has(lines, "SICOOB") && has(lines, "EXTRATO CONTA CORRENTE")
    }

    fn parse(&self, lines: &[PdfLine]) -> Option<ParsedDocument> {
        let (from, last) = find(lines, period)?;
        let mut opening = None;
        let mut closing = None;
        let mut movements = Vec::new();
        for entry in entries(lines, last) {
            let Some(amount) = entry.amount() else {
                continue;
            };
            if entry.history.starts_with(BLOCKED) {
                continue;
            }
            if entry.history.starts_with(OPENING) {
                opening = Some(amount);
            } else if entry.history.starts_with(DAILY) {
                closing = Some(amount);
            } else {
                movements.push(ParsedLine::new(entry.date, name(&entry), amount));
            }
        }
        let opening = opening?;
        let account = find(lines, |text| {
            after(text, "CONTA: ").find_map(|rest| {
                let number: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
                    .collect();
                (!number.is_empty()).then(|| end(&number))
            })
        });
        Some(ParsedDocument {
            issuer: Issuer::Sicoob,
            kind: DocumentKind::Statement,
            account,
            from,
            to: last,
            declared: Some(closing.unwrap_or(opening) - opening),
            lines: movements,
        })
    }
}

/// `PERÍODO: 01/02/2026 - 28/02/2026`.
fn period(text: &str) -> Option<(Date, Date)> {
    after(text, "PERÍODO: ").find_map(|rest| {
        let (from, rest) = day_at(rest)?;
        let (to, _) = day_at(rest.strip_prefix(" - ")?)?;
        Some((from, to))
    })
}

/// As linhas do movimento, de baixo do título ao resumo, cada uma com o que caiu em volta dela.
fn entries(lines: &[PdfLine], last: Date) -> Vec<Entry> {
    let first = |line: &PdfLine| {
        line.cells
            .first()
            .map_or("", |cell| cell.text.as_str())
            .to_owned()
    };
    let mut movement = Movement {
        entries: Vec::new(),
        last,
        waiting: None,
    };
    let start = lines.iter().position(|line| line.text().contains(START));
    let rest = start.map_or(&[][..], |start| &lines[start + 1..]);
    for line in rest
        .iter()
        .take_while(|line| first(line) != END)
        .filter(|line| first(line) != HEADER)
    {
        movement.read(line);
    }
    movement.entries
}

/// O histórico e as linhas sob ele que dão nome a alguém: não o documento, nem um número (um CPF mascarado não tem letra).
fn name(entry: &Entry) -> String {
    join(
        std::iter::once(entry.history.as_str()).chain(
            entry
                .details
                .iter()
                .filter(|detail| {
                    detail.chars().any(char::is_alphabetic) && !detail.starts_with("DOC.:")
                })
                .map(String::as_str),
        ),
    )
}

/// Uma linha enquanto é lida: o dia e o histórico, as linhas sob ela, e o valor e o sinal (`C`, `D`), que podem vir em
/// linhas próprias.
struct Entry {
    date: Date,
    history: String,
    details: Vec<String>,
    value: Option<String>,
    sign: Option<String>,
}

impl Entry {
    /// O valor: um `C`, um `*` ou nenhum sinal positivo, um `D` negativo; nenhum até ele vir.
    fn amount(&self) -> Option<MonetaryAmount> {
        let value = self.value.as_ref()?;
        money(&format!(
            "{value}{}",
            self.sign.as_deref().unwrap_or_default()
        ))
    }

    /// Se o valor já tem o sinal.
    fn signed(&self) -> bool {
        self.sign.is_some()
            || self
                .value
                .as_ref()
                .is_some_and(|value| !value.ends_with(|c: char| c.is_ascii_digit()))
    }
}

struct Movement {
    entries: Vec<Entry>,
    last: Date,
    waiting: Option<String>,
}

impl Movement {
    fn read(&mut self, line: &PdfLine) {
        let Some(first) = line.cells.first().map(|cell| cell.text.clone()) else {
            return;
        };
        let alone = line.cells.len() == 1;
        if is_day_of_month(&first) {
            self.dated(line, &first);
        } else if alone && matches!(first.as_str(), "C" | "D" | "*") {
            if let Some(current) = self.entries.last_mut()
                && !current.signed()
            {
                current.sign = Some(first);
            }
        } else if alone && money(&first).is_some() {
            match self.entries.last_mut() {
                Some(current) if current.value.is_none() => current.value = Some(first),
                _ => self.waiting = Some(first),
            }
        } else if let Some(current) = self.entries.last_mut() {
            current.details.push(line.text());
        }
    }

    fn dated(&mut self, line: &PdfLine, day: &str) {
        let Some(date) = day_of_month(day, self.last) else {
            return;
        };
        let value = column(Some(line), VALUE, i32::MAX);
        let value = if value.is_empty() {
            self.waiting.take()
        } else {
            Some(value)
        };
        self.entries.push(Entry {
            date,
            history: column(Some(line), HISTORY, VALUE),
            details: Vec::new(),
            value,
            sign: None,
        });
    }
}
