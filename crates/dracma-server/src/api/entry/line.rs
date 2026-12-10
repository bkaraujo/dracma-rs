//! Uma linha do formulário de um lançamento (`EntryLine` do Java): `amount` saindo de `from` para `to`, numa parcela e no
//! seu dia, se há; `realized` quando as duas pernas estão; `memo`, o item que a linha é, e `item`, o item de projeto em
//! que está: os da perna que entra, senão os da que sai.

use super::projects::LegItem;
use br_commons::chrono::Date;
use br_commons::money::MonetaryAmount;
use dracma_accounting::domain::{Account, Transaction, TransactionNature, TransactionSplit};
use std::collections::HashMap;

/// A parcela e o seu dia, que agrupam as pernas de uma linha.
type Group = (Option<i32>, Option<Date>);

/// Uma linha.
#[derive(Debug, Clone)]
pub struct EntryLine {
    /// O dia da parcela; `None`, paga de uma vez.
    pub due: Option<Date>,
    /// A parcela.
    pub installment: Option<i32>,
    /// De onde sai.
    pub from: Account,
    /// O valor.
    pub amount: MonetaryAmount,
    /// Para onde vai.
    pub to: Account,
    /// Se as duas pernas estão realizadas.
    pub realized: bool,
    /// O item.
    pub memo: Option<String>,
    /// O item de projeto.
    pub item: Option<LegItem>,
}

impl EntryLine {
    /// As pernas da compra de `transaction` emparelhadas em linhas: em cada parcela (e nas pernas pagas de uma vez), na
    /// ordem gravada, o que sai de uma perna entra na próxima perna que entra, tanto quanto as duas ainda têm; cada linha
    /// no item de `items` em que as suas pernas estão, pelo id da perna.
    pub fn of(transaction: &Transaction, items: &HashMap<String, LegItem>) -> Vec<Self> {
        let mut groups: Vec<(Group, Vec<&TransactionSplit>)> = Vec::new();
        for split in transaction.purchased() {
            let key = (
                split.installment,
                split.installment.map(|_| transaction.effective(split)),
            );
            match groups.iter_mut().find(|(existing, _)| *existing == key) {
                Some((_, legs)) => legs.push(split),
                None => groups.push((key, vec![split])),
            }
        }
        let mut lines = Vec::new();
        for ((installment, due), legs) in groups {
            let outs: Vec<&TransactionSplit> = legs
                .iter()
                .copied()
                .filter(|split| split.nature == TransactionNature::Outgoing)
                .collect();
            let ins: Vec<&TransactionSplit> = legs
                .iter()
                .copied()
                .filter(|split| split.nature == TransactionNature::Incoming)
                .collect();
            pair(
                transaction,
                items,
                installment,
                due,
                &outs,
                &ins,
                &mut lines,
            );
        }
        lines
    }
}

/// As linhas de uma parcela: cada perna que sai emparelhada com as que entram, em ordem, tanto quanto as duas têm.
fn pair(
    transaction: &Transaction,
    items: &HashMap<String, LegItem>,
    installment: Option<i32>,
    due: Option<Date>,
    outs: &[&TransactionSplit],
    ins: &[&TransactionSplit],
    lines: &mut Vec<EntryLine>,
) {
    let mut out_left: Vec<MonetaryAmount> = outs.iter().map(|split| split.amount).collect();
    let mut in_left: Vec<MonetaryAmount> = ins.iter().map(|split| split.amount).collect();
    let (mut out, mut into) = (0, 0);
    while out < out_left.len() && into < in_left.len() {
        let moved = if out_left[out] <= in_left[into] {
            out_left[out]
        } else {
            in_left[into]
        };
        let (leg_out, leg_in) = (outs[out], ins[into]);
        lines.push(EntryLine {
            due,
            installment,
            from: leg_out.account.clone(),
            amount: moved,
            to: leg_in.account.clone(),
            realized: realized(transaction, leg_out) && realized(transaction, leg_in),
            memo: leg_in.memo.clone().or_else(|| leg_out.memo.clone()),
            item: items
                .get(&leg_in.id)
                .or_else(|| items.get(&leg_out.id))
                .cloned(),
        });
        out_left[out] = out_left[out].minus(moved).unwrap_or(MonetaryAmount::ZERO);
        in_left[into] = in_left[into].minus(moved).unwrap_or(MonetaryAmount::ZERO);
        if out_left[out].is_zero() {
            out += 1;
        }
        if in_left[into].is_zero() {
            into += 1;
        }
    }
}

/// A marca de `split`; sem uma, a do lançamento.
fn realized(transaction: &Transaction, split: &TransactionSplit) -> bool {
    split.realized.unwrap_or(transaction.realized)
}
