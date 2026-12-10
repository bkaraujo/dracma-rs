//! O extrato da conta do Santander ("EXTRATO DE CONTA", desde novembro de 2026, `SantanderStatement`): os saldos num
//! quadro no topo, e os movimentos, linha a linha: uma linha com o dia (`dd/MM/yyyy`), a descrição (ou nenhuma) e o valor;
//! uma descrição de duas linhas leva a primeira para cima do dia e a segunda para baixo, e o movimento toma as duas.

use super::{PdfLayout, after, column, day, day_at, end, find, has, join, money};
use crate::domain::{DocumentKind, Issuer, ParsedDocument, ParsedLine};
use br_commons::chrono::Date;
use br_commons::pdf::PdfLine;

const BALANCES: &str = "Saldo inicial";
/// Onde começam a descrição, o valor e o saldo.
const DESCRIPTION: i32 = 100;
const VALUE: i32 = 400;
const BALANCE: i32 = 490;

/// O layout.
pub(crate) struct SantanderStatement;

impl PdfLayout for SantanderStatement {
    fn accepts(&self, lines: &[PdfLine]) -> bool {
        has(lines, "EXTRATO DE CONTA") && has(lines, "DETALHE DOS MOVIMENTOS")
    }

    fn parse(&self, lines: &[PdfLine]) -> Option<ParsedDocument> {
        let period = find(lines, period);
        let start = lines
            .iter()
            .position(|line| line.text().starts_with(BALANCES));
        let boxed = start.and_then(|start| lines.get(start + 1));
        let opening = boxed
            .and_then(|line| line.cells.first())
            .and_then(|cell| money(&cell.text));
        let closing = boxed
            .and_then(|line| line.cells.last())
            .and_then(|cell| money(&cell.text));
        let ((from, to), opening, closing) = (period?, opening?, closing?);
        let mut movement = Movement::default();
        for line in lines {
            movement.read(line);
        }
        let account = find(lines, |text| {
            after(text, "Conta: ").find_map(|rest| {
                let number: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_digit() || *c == '.')
                    .collect();
                (!number.is_empty()).then(|| end(&number))
            })
        });
        Some(ParsedDocument {
            issuer: Issuer::Santander,
            kind: DocumentKind::Statement,
            account,
            from,
            to,
            declared: Some(closing - opening),
            lines: movement.movements,
        })
    }
}

/// `Período: 27/10/2026 a 25/11/2026`.
fn period(text: &str) -> Option<(Date, Date)> {
    after(text, "Período: ").find_map(|rest| {
        let (from, rest) = day_at(rest)?;
        let (to, _) = day_at(rest.strip_prefix(" a ")?)?;
        Some((from, to))
    })
}

#[derive(Default)]
struct Movement {
    movements: Vec<ParsedLine>,
    above: String,
    under: Option<usize>,
}

impl Movement {
    fn read(&mut self, line: &PdfLine) {
        let Some(first) = line.cells.first() else {
            return;
        };
        if let Some(date) = day(&first.text) {
            self.dated(line, date);
        } else if line.cells.len() == 1 && first.left >= DESCRIPTION && first.left < VALUE {
            self.part(&first.text);
        }
    }

    fn dated(&mut self, line: &PdfLine, date: Date) {
        let own = column(Some(line), DESCRIPTION, VALUE);
        let Some(value) = money(&column(Some(line), VALUE, BALANCE)) else {
            return;
        };
        let name = if own.is_empty() {
            self.above.clone()
        } else {
            own.clone()
        };
        self.movements.push(ParsedLine::new(date, name, value));
        self.under = own.is_empty().then(|| self.movements.len() - 1);
        self.above.clear();
    }

    /// Uma linha de uma descrição de duas: a primeira, acima do dia, espera por ele; a segunda vai para o movimento acima.
    fn part(&mut self, text: &str) {
        match self.under.take() {
            None => text.clone_into(&mut self.above),
            Some(under) => {
                let taken = &mut self.movements[under];
                taken.name = join([taken.name.as_str(), text]);
            }
        }
    }
}
