//! O que o livro diz de um nome ([`name_key`]), para uma importação numa conta (`ImportHistory`): cada lançamento é
//! conhecido pelo nome e pela descrição, com a sua categoria, a perna que tem fora da conta (uma despesa ou receita
//! primeiro; senão a outra conta de uma transferência).

use crate::domain::{DescriptionUse, NameUse, PastTransaction, name_key};
use br_commons::chrono::YearMonth;
use br_commons::money::MonetaryAmount;
use dracma_accounting::domain::Account;
use std::collections::HashMap;

/// O efeito de `net` (o que entrou menos o que saiu) no saldo mostrado de `account`.
pub fn effect(account: &Account, net: MonetaryAmount) -> MonetaryAmount {
    if account.accounting().reversed {
        net.negate()
    } else {
        net
    }
}

/// O efeito de `transaction` no saldo de `scope`: o que moveu nela e nas contas abaixo dela.
pub fn value(scope: &Account, transaction: &PastTransaction) -> MonetaryAmount {
    transaction
        .legs
        .iter()
        .filter(|leg| leg.account.within(scope))
        .fold(MonetaryAmount::ZERO, |sum, leg| {
            sum + effect(&leg.account, leg.net())
        })
}

/// Um lançamento como o histórico o conhece: o nome mostrado, a descrição, a categoria e o mês.
#[derive(Debug, Clone)]
struct Past {
    shown: String,
    description: Option<String>,
    category: Account,
    month: YearMonth,
}

/// O histórico dos nomes.
pub(crate) struct ImportHistory {
    by_key: HashMap<String, Vec<Past>>,
}

impl ImportHistory {
    /// O histórico de `transactions` para uma importação em `account`.
    pub(crate) fn new(account: &Account, transactions: &[PastTransaction]) -> Self {
        let mut by_key: HashMap<String, Vec<Past>> = HashMap::new();
        for transaction in transactions {
            let Some(category) = category(account, transaction) else {
                continue;
            };
            let description = transaction
                .description
                .clone()
                .filter(|text| !text.trim().is_empty());
            let past = Past {
                shown: if transaction.name.trim().is_empty() {
                    description.clone().unwrap_or_default()
                } else {
                    transaction.name.clone()
                },
                description: description.clone(),
                category: category.clone(),
                month: transaction.date.year_month(),
            };
            let mut keys = vec![
                name_key(&transaction.name),
                name_key(description.as_deref().unwrap_or_default()),
            ];
            keys.dedup();
            for key in keys.into_iter().filter(|key| !key.is_empty()) {
                by_key.entry(key).or_default().push(past.clone());
            }
        }
        Self { by_key }
    }

    fn pasts(&self, key: &str) -> &[Past] {
        self.by_key.get(key).map_or(&[], Vec::as_slice)
    }

    /// Os nomes usados antes com `key`, cada um com uma categoria: o mais usado primeiro, depois o mais recente.
    pub(crate) fn names(&self, key: &str) -> Vec<NameUse> {
        let mut grouped: Vec<NameUse> = Vec::new();
        for past in self.pasts(key) {
            match grouped
                .iter_mut()
                .find(|use_| use_.name == past.shown && use_.category == past.category)
            {
                Some(use_) => {
                    use_.uses += 1;
                    use_.last = use_.last.max(past.month);
                }
                None => grouped.push(NameUse {
                    name: past.shown.clone(),
                    category: past.category.clone(),
                    uses: 1,
                    last: past.month,
                }),
            }
        }
        grouped.sort_by(|a, b| b.uses.cmp(&a.uses).then(b.last.cmp(&a.last)));
        grouped
    }

    /// As descrições dadas antes a `key`: a mais usada primeiro.
    pub(crate) fn descriptions(&self, key: &str) -> Vec<DescriptionUse> {
        let mut counted: Vec<DescriptionUse> = Vec::new();
        for description in self
            .pasts(key)
            .iter()
            .filter_map(|past| past.description.as_ref())
        {
            match counted
                .iter_mut()
                .find(|use_| use_.description == *description)
            {
                Some(use_) => use_.uses += 1,
                None => counted.push(DescriptionUse {
                    description: description.clone(),
                    uses: 1,
                }),
            }
        }
        counted.sort_by_key(|use_| std::cmp::Reverse(use_.uses));
        counted
    }

    /// A categoria mais usada com `key` (a primeira vista, num empate); nenhuma quando o nome é novo.
    pub(crate) fn category(&self, key: &str) -> Option<Account> {
        let mut counted: Vec<(&Account, usize)> = Vec::new();
        for past in self.pasts(key) {
            match counted
                .iter_mut()
                .find(|(account, _)| **account == past.category)
            {
                Some((_, count)) => *count += 1,
                None => counted.push((&past.category, 1)),
            }
        }
        counted
            .into_iter()
            .fold(
                None,
                |best: Option<(&Account, usize)>, (account, count)| match best {
                    Some(best) if best.1 >= count => Some(best),
                    _ => Some((account, count)),
                },
            )
            .map(|(account, _)| account.clone())
    }
}

/// A perna de `transaction` fora de `account`: uma despesa ou receita primeiro; nenhuma quando não tem perna fora dela.
pub(crate) fn category(account: &Account, transaction: &PastTransaction) -> Option<Account> {
    let others: Vec<&Account> = transaction
        .legs
        .iter()
        .map(|leg| &leg.account)
        .filter(|other| !other.within(account))
        .collect();
    others
        .iter()
        .find(|other| !other.kind.nature.financial)
        .or_else(|| others.first())
        .map(|other| (*other).clone())
}
