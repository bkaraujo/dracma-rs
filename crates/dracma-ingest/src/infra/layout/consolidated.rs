//! O extrato mensal do Santander ("EXTRATO CONSOLIDADO INTELIGENTE", até outubro de 2026, `SantanderConsolidated`). Só o
//! movimento da conta corrente é lido, de baixo do seu cabeçalho; os outros quadros ficam. Um dia abre os movimentos dele;
//! um movimento começa um pouco à esquerda da sua coluna, as linhas que dizem mais dele ficam na coluna; o primeiro
//! "SALDO EM" é o saldo inicial, o seguinte o final, e termina a leitura.

use super::{PdfLayout, day_of_month, end, find, has, is_day_of_month, join, money};
use crate::domain::{DocumentKind, Issuer, ParsedDocument, ParsedLine};
use br_commons::chrono::{Date, YearMonth};
use br_commons::money::MonetaryAmount;
use br_commons::pdf::{PdfCell, PdfLine};

const MONTHS: [&str; 12] = [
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
const HEADER: &str = "Nº Documento";
const BALANCE: &str = "SALDO EM";
/// Onde começam um movimento, as linhas sob ele, os valores e os saldos; depois de `OTHER`, coluna nenhuma dele.
const MOVEMENT: i32 = 50;
const DETAIL: i32 = 62;
const OTHER: i32 = 75;
const VALUES: i32 = 380;
const BALANCES: i32 = 490;

/// O layout.
pub(crate) struct SantanderConsolidated;

impl PdfLayout for SantanderConsolidated {
    fn accepts(&self, lines: &[PdfLine]) -> bool {
        has(lines, "EXTRATO CONSOLIDADO INTELIGENTE")
    }

    fn parse(&self, lines: &[PdfLine]) -> Option<ParsedDocument> {
        let period = find(lines, month)?;
        let mut movement = Movement {
            movements: Vec::new(),
            opening: None,
            closing: None,
            last: period.last_day(),
            day: None,
        };
        let start = lines.iter().position(|line| line.text().contains(HEADER));
        for line in start.map_or(&[][..], |start| &lines[start..]) {
            if !line.text().contains(HEADER) && !movement.read(line) {
                break;
            }
        }
        let opening = movement.opening?;
        let closing = movement.closing?;
        let account = find(lines, account);
        Some(ParsedDocument {
            issuer: Issuer::Santander,
            kind: DocumentKind::Statement,
            account,
            from: period.first_day(),
            to: period.last_day(),
            declared: Some(closing - opening),
            lines: movement.movements,
        })
    }
}

/// `dezembro/2025`, em qualquer lugar.
fn month(text: &str) -> Option<YearMonth> {
    MONTHS.iter().enumerate().find_map(|(index, name)| {
        text.match_indices(&format!("{name}/"))
            .find_map(|(at, found)| {
                let rest = &text[at + found.len()..];
                let year = rest
                    .get(..4)
                    .filter(|year| year.bytes().all(|b| b.is_ascii_digit()))?;
                YearMonth::new(year.parse().ok()?, u8::try_from(index + 1).ok()?)
            })
    })
}

/// A linha inteira `0001 01.234567-8`: o final da conta.
fn account(text: &str) -> Option<String> {
    let (agency, number) = text.split_once(' ')?;
    let bytes = number.as_bytes();
    let shaped = agency.len() == 4
        && agency.bytes().all(|b| b.is_ascii_digit())
        && bytes.len() == 11
        && bytes[2] == b'.'
        && bytes[9] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(at, b)| at == 2 || at == 9 || b.is_ascii_digit());
    shaped.then(|| end(number))
}

struct Movement {
    movements: Vec<ParsedLine>,
    opening: Option<MonetaryAmount>,
    closing: Option<MonetaryAmount>,
    last: Date,
    day: Option<Date>,
}

impl Movement {
    /// Lê `line`; falso depois de lido o saldo final.
    fn read(&mut self, line: &PdfLine) -> bool {
        let mut cells = &line.cells[..];
        if let Some(first) = cells.first()
            && is_day_of_month(&first.text)
        {
            self.day = day_of_month(&first.text, self.last);
            cells = &cells[1..];
        }
        let Some(first) = cells.first() else {
            return true;
        };
        if first.left < DETAIL {
            self.movement(first, cells);
        } else if first.left < OTHER {
            return self.detail(first, cells);
        }
        true
    }

    fn movement(&mut self, first: &PdfCell, cells: &[PdfCell]) {
        if let (true, Some(day), Some(value)) = (first.left >= MOVEMENT, self.day, value(cells)) {
            self.movements
                .push(ParsedLine::new(day, join([first.text.as_str()]), value));
        }
    }

    fn detail(&mut self, first: &PdfCell, cells: &[PdfCell]) -> bool {
        if first.text.starts_with(BALANCE) {
            let balance = cells.last().and_then(|cell| money(&cell.text));
            if self.opening.is_none() {
                self.opening = balance;
                return true;
            }
            self.closing = balance;
            return false;
        }
        if cells.len() == 1
            && let Some(taken) = self.movements.last_mut()
        {
            taken.name = join([taken.name.as_str(), first.text.as_str()]);
        }
        true
    }
}

/// O valor de um movimento: o primeiro de uma célula de dois (valor e saldo), ou o de uma célula na sua coluna.
fn value(cells: &[PdfCell]) -> Option<MonetaryAmount> {
    let cell = cells.iter().find(|cell| {
        cell.left >= VALUES && (cell.text.split_whitespace().count() == 2 || cell.left < BALANCES)
    })?;
    money(cell.text.split_whitespace().next().unwrap_or_default())
}
