//! O que um crédito pode estornar das compras pagas pela conta nos [`MONTHS`] meses até o seu dia (`ImportTargets`): uma
//! parcela ainda não estornada, inteira, quando os seus itens somam o crédito; senão parte de um item dela com memo, como
//! devolução, quando o item é ao menos o crédito. As parcelas inteiras primeiro, depois as mais recentes.

use super::history::effect;
use crate::domain::{ImportTarget, ParsedLine, PastTransaction};
use br_commons::chrono::Date;
use br_commons::money::MonetaryAmount;
use dracma_accounting::domain::Account;
use std::collections::{BTreeMap, HashSet};

/// Quantos meses antes do crédito uma compra pode ser estornada.
pub const MONTHS: i32 = 12;

/// `date` `months` meses antes, no mesmo dia ou no último do mês (o `minusMonths` do Java).
pub fn months_before(date: Date, months: i32) -> Date {
    date.year_month()
        .plus_months(-months)
        .day_or_last(date.day())
}

/// O que estorna.
pub(crate) struct ImportTargets<'a> {
    account: &'a Account,
    purchases: &'a [PastTransaction],
}

impl<'a> ImportTargets<'a> {
    pub(crate) fn new(account: &'a Account, purchases: &'a [PastTransaction]) -> Self {
        Self { account, purchases }
    }

    pub(crate) fn of(&self, line: &ParsedLine) -> Vec<ImportTarget> {
        // o que a linha move na conta, como perna: entrando, um crédito
        let credit = effect(self.account, line.amount);
        if !credit.is_positive() {
            return Vec::new();
        }
        let first = months_before(line.date, MONTHS);
        let mut targets = Vec::new();
        for purchase in self.purchases {
            if purchase.date < first || purchase.date > line.date {
                continue;
            }
            let reversed: HashSet<i64> = purchase
                .reversed_installments()
                .map(|leg| leg.number())
                .collect();
            let mut installments: BTreeMap<i64, Vec<_>> = BTreeMap::new();
            for leg in purchase.purchased() {
                installments.entry(leg.number()).or_default().push(leg);
            }
            for (number, legs) in installments {
                if reversed.contains(&number) {
                    continue;
                }
                let Some(paid) = legs
                    .iter()
                    .find(|leg| !leg.incoming && leg.account.within(self.account))
                else {
                    continue;
                };
                let items: Vec<_> = legs
                    .iter()
                    .filter(|leg| leg.incoming && !leg.account.within(self.account))
                    .collect();
                let day = paid.effective;
                let total = items
                    .iter()
                    .fold(MonetaryAmount::ZERO, |sum, item| sum + item.amount);
                if total == credit {
                    if let Some(first) = items.first() {
                        targets.push(ImportTarget {
                            purchase: purchase.clone(),
                            installment: number,
                            item: None,
                            day,
                            amount: total,
                            category: first.account.clone(),
                        });
                    }
                    continue;
                }
                for item in items
                    .iter()
                    .filter(|item| item.memo.is_some() && item.amount.minor() >= credit.minor())
                {
                    targets.push(ImportTarget {
                        purchase: purchase.clone(),
                        installment: number,
                        item: Some((**item).clone()),
                        day,
                        amount: item.amount,
                        category: item.account.clone(),
                    });
                }
            }
        }
        targets.sort_by(|a, b| b.whole().cmp(&a.whole()).then(b.day.cmp(&a.day)));
        targets
    }
}
