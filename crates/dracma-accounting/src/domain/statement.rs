//! O extrato de uma conta (e do que pende dela) de `first` a `last`, um mês ou um ano (`Statement` do Java): o saldo de
//! que parte e os seus lançamentos, em ordem. Dinheiro que entra sobe o saldo e o que sai o baixa, menos em receita e
//! patrimônio, que se leem ao contrário ([`AccountType::reversed`](super::AccountType)).
//!
//! As linhas têm também os planejados ([`Transaction::realized`]): eles nunca movem o saldo realizado (`opening`,
//! [`Statement::increases`], [`Statement::decreases`], [`Statement::closing`]); `pending` tem os planejados antes de
//! `first`, para o saldo projetado que a tela do extrato soma.

use super::{Account, Transaction, TransactionSplit};
use br_commons::chrono::Date;
use br_commons::money::MonetaryAmount;
use std::collections::HashMap;

/// O líquido de algumas contas antes de um dia, lido de uma vez: `realized`, dos lançamentos realizados; `planned`, dos
/// planejados. Uma conta sem essas pernas não está no mapa.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Opening {
    /// O que entrou menos o que saiu, dos realizados.
    pub realized: HashMap<Account, MonetaryAmount>,
    /// O mesmo, dos planejados.
    pub planned: HashMap<Account, MonetaryAmount>,
}

/// O extrato de `account`.
#[derive(Debug, Clone)]
pub struct Statement {
    /// A conta.
    pub account: Account,
    /// O primeiro dia.
    pub first: Date,
    /// O último dia.
    pub last: Date,
    /// O saldo realizado antes de `first`.
    pub opening: MonetaryAmount,
    /// O que os planejados antes de `first` movem.
    pub pending: MonetaryAmount,
    /// Os lançamentos do período, a compra mais recente primeiro.
    pub lines: Vec<Transaction>,
}

impl Statement {
    /// O que os realizados subiram o saldo no período.
    pub fn increases(&self) -> MonetaryAmount {
        self.sum(MonetaryAmount::is_positive)
    }

    /// O que os realizados baixaram o saldo no período.
    pub fn decreases(&self) -> MonetaryAmount {
        self.sum(MonetaryAmount::is_negative)
    }

    /// `opening + increases + decreases`.
    pub fn closing(&self) -> MonetaryAmount {
        self.opening + self.increases() + self.decreases()
    }

    /// O efeito de `transaction` no saldo deste extrato.
    pub fn value(&self, transaction: &Transaction) -> MonetaryAmount {
        value(&self.account, transaction)
    }

    /// A parte de [`Statement::value`] movida pelos estornos (`reversal`) ou pela compra.
    pub fn value_of(&self, transaction: &Transaction, reversal: bool) -> MonetaryAmount {
        transaction
            .splits
            .iter()
            .filter(|split| split.reversal == reversal && split.account.within(&self.account))
            .fold(MonetaryAmount::ZERO, |sum, split| sum + split_effect(split))
    }

    /// As contas de `transaction` fora deste extrato: de onde o dinheiro veio ou para onde foi.
    pub fn counterparts(&self, transaction: &Transaction) -> Vec<Account> {
        let mut found: Vec<Account> = Vec::new();
        for split in &transaction.splits {
            if !split.account.within(&self.account) && !found.contains(&split.account) {
                found.push(split.account.clone());
            }
        }
        found
    }

    /// Os valores das linhas realizadas que `kept` guarda; uma compra e o seu estorno contam cada um do seu lado.
    fn sum(&self, kept: impl Fn(MonetaryAmount) -> bool) -> MonetaryAmount {
        self.lines
            .iter()
            .filter(|line| line.realized)
            .flat_map(|line| [self.value_of(line, false), self.value_of(line, true)])
            .filter(|amount| kept(*amount))
            .fold(MonetaryAmount::ZERO, |sum, amount| sum + amount)
    }
}

/// O efeito de `transaction` no saldo de `scope`: o que se moveu nela e nas contas abaixo dela.
pub fn value(scope: &Account, transaction: &Transaction) -> MonetaryAmount {
    transaction
        .splits
        .iter()
        .filter(|split| split.account.within(scope))
        .fold(MonetaryAmount::ZERO, |sum, split| sum + split_effect(split))
}

/// O efeito de `net`, o que entrou menos o que saiu, no saldo mostrado de `account`.
pub fn effect(account: &Account, net: MonetaryAmount) -> MonetaryAmount {
    if account.accounting().reversed {
        net.negate()
    } else {
        net
    }
}

/// O efeito da perna no saldo mostrado da sua conta.
fn split_effect(split: &TransactionSplit) -> MonetaryAmount {
    effect(&split.account, split.signed())
}

#[cfg(test)]
mod tests {
    use super::effect;
    use crate::domain::Account;
    use crate::domain::testing::kind;
    use br_commons::money::MonetaryAmount;

    /// `StatementEffectTest`: dinheiro que entra sobe o saldo mostrado, menos em receita e patrimônio.
    #[test]
    fn income_and_equity_read_the_other_way_round() {
        let ten = MonetaryAmount::of_whole(10);
        let codes = [
            "ASSET",
            "LIABILITY",
            "EQUITY",
            "INCOME",
            "EXPENSE",
            "BANK",
            "CASH",
            "CREDIT",
            "BROKER",
        ];
        for code in codes {
            let kind = kind(code);
            let root = if kind.nature.financial {
                super::super::testing::kind("ASSET")
            } else {
                kind.clone()
            };
            let reversed = ["INCOME", "EQUITY"].contains(&root.code.as_str());
            let root = Account::new("root", root.code.clone(), root, None);
            let account = Account::new("account", "Conta", kind, Some(root));
            let expected = if reversed { ten.negate() } else { ten };
            assert_eq!(effect(&account, ten), expected, "{code}");
        }
    }
}
