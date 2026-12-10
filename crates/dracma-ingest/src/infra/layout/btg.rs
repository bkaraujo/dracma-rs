//! O extrato da conta do BTG Pactual (`BtgStatement`): uma linha por movimento, com o dia e a hora, a categoria, a
//! transação, a descrição e o valor; depois dos movimentos de um dia, o saldo dele ("Saldo Diário"). Uma célula de duas
//! linhas leva a primeira para cima do movimento, que a toma. O nome é a transação e a descrição; a categoria do banco não
//! é lida. O saldo de um dia tem o rendimento da conta, que linha nenhuma mostra: ele vira uma linha ([`YIELD`]), e assim
//! também o que o saldo do topo ("Saldo final", "Saldo atual") tem a mais que o último de um dia. O total é esse saldo menos
//! o inicial (o primeiro saldo de um dia menos os movimentos desse dia).

use super::{PdfLayout, after, column, day, day_at, end, find, has, join, money};
use crate::domain::{DocumentKind, Issuer, ParsedDocument, ParsedLine};
use br_commons::chrono::Date;
use br_commons::money::MonetaryAmount;
use br_commons::pdf::PdfLine;

/// O nome da linha do rendimento da conta.
pub(crate) const YIELD: &str = "Rendimento da conta";
/// O saldo de um dia.
const BALANCE: &str = "Saldo Diário";
/// Onde começam as colunas da transação, da descrição e do valor.
const TRANSACTION: i32 = 170;
const DESCRIPTION: i32 = 295;
const VALUE: i32 = 500;

/// O layout.
pub(crate) struct BtgStatement;

impl PdfLayout for BtgStatement {
    fn accepts(&self, lines: &[PdfLine]) -> bool {
        has(lines, "Extrato de conta corrente") && has(lines, "BTG Pactual")
    }

    fn parse(&self, lines: &[PdfLine]) -> Option<ParsedDocument> {
        let (from, to) = find(lines, period)?;
        let account = find(lines, |text| {
            after(text, "Conta: ").find_map(|rest| {
                let number: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_digit() || *c == '-')
                    .collect();
                (!number.is_empty()).then(|| end(&number))
            })
        });
        let mut movement = Movement {
            movements: Vec::new(),
            opening: None,
            balance: None,
            day: MonetaryAmount::ZERO,
            above: None,
        };
        for line in lines {
            movement.read(line);
        }
        movement.close(to, find(lines, last_balance));
        Some(ParsedDocument {
            issuer: Issuer::Btg,
            kind: DocumentKind::Statement,
            account,
            from,
            to,
            declared: movement.declared(),
            lines: movement.movements,
        })
    }
}

/// `Período do 01/01/2026 a 31/03/2026`.
fn period(text: &str) -> Option<(Date, Date)> {
    after(text, "Período do ").find_map(|rest| {
        let (from, rest) = day_at(rest)?;
        let (to, _) = day_at(rest.strip_prefix(" a ")?)?;
        Some((from, to))
    })
}

/// `Saldo final R$ 1.106,80` ou `Saldo atual -R$ 10,00`.
fn last_balance(text: &str) -> Option<MonetaryAmount> {
    ["Saldo final ", "Saldo atual "].iter().find_map(|literal| {
        after(text, literal).find_map(|rest| {
            let sign = usize::from(rest.starts_with('-'));
            let number = rest[sign..].strip_prefix("R$ ")?;
            let integer = number
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .count();
            let cents = number[integer..].strip_prefix(',')?;
            if integer == 0 || cents.len() < 2 || !cents[..2].bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            money(&rest[..sign + 3 + integer + 3])
        })
    })
}

/// O dia e a hora de um movimento (`02/01/2026 11h54`): o dia.
fn when(text: &str) -> Option<Date> {
    let bytes = text.as_bytes();
    let hour = bytes.len() == 16
        && bytes[10] == b' '
        && bytes[13] == b'h'
        && [11, 12, 14, 15]
            .iter()
            .all(|&at| bytes[at].is_ascii_digit());
    if hour { day(&text[..10]) } else { None }
}

/// O texto das colunas `from`..`to` da linha, senão o da linha de cima.
fn either(line: &PdfLine, above: Option<&PdfLine>, from: i32, to: i32) -> String {
    let own = column(Some(line), from, to);
    if own.is_empty() {
        column(above, from, to)
    } else {
        own
    }
}

/// Os movimentos, lidos linha a linha, e o rendimento que nenhuma linha mostra.
struct Movement {
    movements: Vec<ParsedLine>,
    opening: Option<MonetaryAmount>,
    balance: Option<MonetaryAmount>,
    day: MonetaryAmount,
    above: Option<PdfLine>,
}

impl Movement {
    fn read(&mut self, line: &PdfLine) {
        let Some(date) = line.cells.first().and_then(|first| when(&first.text)) else {
            self.above = Some(line.clone());
            return;
        };
        let above = self.above.take();
        let Some(value) = money(&column(Some(line), VALUE, i32::MAX)) else {
            return;
        };
        let transaction = either(line, above.as_ref(), TRANSACTION, DESCRIPTION);
        let description = either(line, above.as_ref(), DESCRIPTION, VALUE);
        if description == BALANCE {
            self.balance(date, value);
        } else {
            let name = join([transaction.as_str(), description.as_str()]);
            self.day = self.day + value;
            self.movements.push(ParsedLine::new(date, name, value));
        }
    }

    /// O saldo em `date`: o que ele tem a mais que o saldo anterior e os movimentos é o rendimento.
    fn balance(&mut self, date: Date, value: MonetaryAmount) {
        match self.balance {
            None => self.opening = Some(value - self.day),
            Some(before) => {
                let gain = value - before - self.day;
                if !gain.is_zero() {
                    self.movements.push(ParsedLine::new(date, YIELD, gain));
                }
            }
        }
        self.balance = Some(value);
        self.day = MonetaryAmount::ZERO;
    }

    /// O saldo do topo, em `to`, fecha o último dia; sem saldo de um dia, não há total.
    fn close(&mut self, to: Date, last: Option<MonetaryAmount>) {
        if let (Some(_), Some(last)) = (self.balance, last) {
            self.balance(to, last);
        }
    }

    /// O saldo final menos o inicial; nenhum sem saldo de um dia.
    fn declared(&self) -> Option<MonetaryAmount> {
        Some(self.balance? - self.opening?)
    }
}
