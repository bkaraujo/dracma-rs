//! O extrato do cartão de benefícios da Flash, um CSV (`FlashCsv`): `Data,Hora,Movimentação,Valor,Meio de Pagamento,Saldo`,
//! uma linha por movimento, a mais recente primeiro, cada uma com o saldo depois dela. O saldo final é o da primeira linha;
//! o inicial, o da última antes dela.

use super::{day, join, money};
use crate::domain::{DocumentKind, Issuer, ParsedDocument, ParsedLine};

/// O cabeçalho.
pub(crate) const HEADER: &str = "Data,Hora,Movimentação,Valor,Meio de Pagamento,Saldo";
const COLUMNS: usize = 6;
const NAME: usize = 2;
const VALUE: usize = 3;
const BALANCE: usize = 5;

/// O layout.
pub(crate) struct FlashCsv;

impl FlashCsv {
    /// Se `text` é um extrato da Flash.
    pub(crate) fn accepts(text: &str) -> bool {
        text.trim().starts_with(HEADER)
    }

    /// O documento de `text`; nenhum quando uma linha está fora da forma, ou não há nenhuma.
    pub(crate) fn parse(text: &str) -> Option<ParsedDocument> {
        let mut movements = Vec::new();
        let mut balances = Vec::new();
        for row in text
            .trim()
            .lines()
            .skip(1)
            .filter(|row| !row.trim().is_empty())
        {
            let fields = fields(row);
            if fields.len() != COLUMNS {
                return None;
            }
            let value = money(&fields[VALUE])?;
            let balance = money(&fields[BALANCE])?;
            let date = day(&fields[0])?;
            movements.push(ParsedLine::new(date, join([fields[NAME].as_str()]), value));
            balances.push(balance);
        }
        let (last, first) = (movements.last()?, balances.first()?);
        let opening = *balances.last()? - last.amount;
        let from = movements.iter().map(|line| line.date).min()?;
        let to = movements.iter().map(|line| line.date).max()?;
        Some(ParsedDocument {
            issuer: Issuer::Flash,
            kind: DocumentKind::Statement,
            account: None,
            from,
            to,
            declared: Some(*first - opening),
            lines: movements,
        })
    }
}

/// Os campos de uma linha: separados por vírgulas; um campo entre aspas pode ter vírgulas.
fn fields(row: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    for c in row.chars() {
        match c {
            '"' => quoted = !quoted,
            ',' if !quoted => fields.push(std::mem::take(&mut field)),
            _ => field.push(c),
        }
    }
    fields.push(field);
    fields
}
