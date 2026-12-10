//! As regras de uma compra parcelada, o único jeito de fazer as suas pernas (`Installments` do Java). Uma compra de
//! `amount` de uma conta para outra, em `total` parcelas, guardada da parcela `first` em diante, tem um par de pernas
//! por parcela, a saída da origem e a entrada no destino, cada parcela somando zero:
//! - os valores seguem a regra brasileira ([`amounts`]): `amount` dividido pelas parcelas guardadas, cortado no centavo,
//!   e os centavos que sobram na primeira guardada;
//! - a parcela n conta na data da compra mais n − 1 meses ([`due`]), no último dia de um mês mais curto;
//! - vista primeiro na parcela k, a compra é datada k − 1 meses antes do dia em que aparece ([`posted_on`]).

use super::Account;
use super::transaction::{Transaction, TransactionNature, TransactionSplit};
use br_commons::chrono::Date;
use br_commons::money::MonetaryAmount;

/// O máximo de parcelas: o que `num_installment_total` e `num_installment`, `numeric(3)`, guardam.
pub const MAX: i32 = 999;

/// O código do tipo de uma conta de cartão de crédito.
const CARD: &str = "CREDIT";

/// Se `transaction` foi comprado num cartão de crédito, o dinheiro saindo de um: as contas são da compra inteira.
pub fn on_credit(transaction: &Transaction) -> bool {
    transaction
        .splits
        .iter()
        .any(|split| split.nature == TransactionNature::Outgoing && split.account.kind.code == CARD)
}

/// `date` mais `months` meses; um mês mais curto dá o seu último dia (`LocalDate.plusMonths`).
pub fn plus_months(date: Date, months: i32) -> Date {
    date.year_month()
        .plus_months(months)
        .day_or_last(date.day())
}

/// O dia em que a parcela `installment` de uma compra em `posted_on` conta.
pub fn due(posted_on: Date, installment: i32) -> Date {
    plus_months(posted_on, installment - 1)
}

/// A provável data de uma compra cuja parcela `installment` aparece em `seen_on`.
pub fn posted_on(seen_on: Date, installment: i32) -> Date {
    plus_months(seen_on, 1 - installment)
}

/// `amount` em `count` parcelas: cada uma a divisão cortada no centavo, a primeira com os centavos que sobram.
/// R$ 100,00 em 3: 33,34, 33,33 e 33,33.
pub fn amounts(amount: MonetaryAmount, count: usize) -> Vec<MonetaryAmount> {
    amount.split(count).unwrap_or_default()
}

/// As pernas das parcelas `first` a `total` de uma compra de `amount` de `from` para `to`, por parcela: em cada uma, a
/// saída de `from` e depois a entrada em `to`, ambas do valor da parcela.
pub fn legs(
    from: &Account,
    to: &Account,
    amount: MonetaryAmount,
    total: i32,
    first: i32,
) -> Vec<TransactionSplit> {
    let count = usize::try_from(total - first + 1).unwrap_or(0);
    let mut legs = Vec::with_capacity(count * 2);
    for (installment, each) in (first..).zip(amounts(amount, count)) {
        for (account, nature) in [
            (from, TransactionNature::Outgoing),
            (to, TransactionNature::Incoming),
        ] {
            legs.push(TransactionSplit::with(
                br_commons::strings::uuid(),
                account.clone(),
                nature,
                each,
                Some(installment),
                None,
            ));
        }
    }
    legs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::testing::account;

    fn cents(values: &[i64]) -> Vec<MonetaryAmount> {
        values.iter().map(|&c| MonetaryAmount::cents(c)).collect()
    }

    fn day(year: i32, month: u8, day: u8) -> Date {
        Date::new(year, month, day).unwrap()
    }

    #[test]
    fn the_cents_left_over_go_in_the_first_installment() {
        assert_eq!(
            amounts(MonetaryAmount::cents(10_000), 3),
            cents(&[3334, 3333, 3333])
        );
        assert_eq!(
            amounts(MonetaryAmount::cents(10_000), 7),
            cents(&[1432, 1428, 1428, 1428, 1428, 1428, 1428])
        );
        assert_eq!(
            amounts(MonetaryAmount::cents(30_000), 3),
            cents(&[10_000, 10_000, 10_000])
        );
    }

    #[test]
    fn each_installment_counts_a_month_after_the_previous_one_on_the_last_day_of_a_shorter_month() {
        let bought = day(2026, 1, 31);
        assert_eq!(due(bought, 1), day(2026, 1, 31));
        assert_eq!(due(bought, 2), day(2026, 2, 28));
        assert_eq!(due(bought, 3), day(2026, 3, 31));
    }

    #[test]
    fn seen_at_installment_k_the_purchase_is_dated_so_that_installment_k_counts_on_the_day_it_shows()
     {
        let posted = posted_on(day(2026, 11, 8), 3);
        assert_eq!(posted, day(2026, 9, 8));
        assert_eq!(due(posted, 3), day(2026, 11, 8));
    }

    #[test]
    fn each_installment_kept_is_a_pair_from_the_source_to_the_destination() {
        let card = account("CREDIT");
        let food = account("EXPENSE");

        let legs = legs(&card, &food, MonetaryAmount::cents(24_000), 10, 9);

        let shown: Vec<String> = legs
            .iter()
            .map(|leg| {
                format!(
                    "{} {} {}",
                    leg.number(),
                    leg.nature.code(),
                    leg.amount.plain()
                )
            })
            .collect();
        assert_eq!(
            shown,
            [
                "9 OUTGOING 120.00",
                "9 INCOMING 120.00",
                "10 OUTGOING 120.00",
                "10 INCOMING 120.00"
            ]
        );
        let accounts: Vec<&Account> = legs.iter().map(|leg| &leg.account).collect();
        assert_eq!(accounts, [&card, &food, &card, &food]);
    }
}
