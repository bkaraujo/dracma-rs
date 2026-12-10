//! Casos de uso.
//!
//! Um orçamento planeja um ano de [`YEAR_MIN`] a [`YEAR_MAX`], e cada valor que planeja é positivo e cabe na coluna que o
//! guarda ([`amount_max`]), numa conta gravada que um orçamento planeja ([`plans`]) e sem subcontas, uma vez por conta e
//! mês. Gravar substitui tudo o que se planejou antes.

use crate::domain::{
    Budget, BudgetItem, BudgetRepository, MONTHS, RealizedRepository, YEAR_MAX, YEAR_MIN,
    amount_max, plans,
};
use br_commons::args;
use br_commons::business::BusinessError;
use br_commons::money::MonetaryAmount;
use dracma_accounting::app::{Transactions, in_transaction};
use dracma_accounting::domain::{Account, AccountRebased, AccountRepository, AccountingResult};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// O ano fora da faixa.
pub const YEAR_KEY: &str = "budget.year.range";
/// Um valor zero ou negativo.
pub const NOT_POSITIVE_KEY: &str = "budget.item.not_positive";
/// Um valor maior que [`amount_max`].
pub const TOO_LARGE_KEY: &str = "budget.item.too_large";
/// Uma conta que o orçamento não planeja.
pub const ACCOUNT_KEY: &str = "budget.item.account";
/// Dois valores para a mesma conta e mês.
pub const REPEATED_KEY: &str = "budget.item.repeated";

/// O orçamento do ano (`BudgetUseCase`).
#[derive(Clone)]
pub struct BudgetUseCase {
    budgets: Arc<dyn BudgetRepository>,
    accounts: Arc<dyn AccountRepository>,
    realized: Arc<dyn RealizedRepository>,
    transactions: Arc<dyn Transactions>,
}

impl BudgetUseCase {
    /// Sobre os orçamentos, o plano de contas, o realizado e a porta de transação.
    pub fn new(
        budgets: Arc<dyn BudgetRepository>,
        accounts: Arc<dyn AccountRepository>,
        realized: Arc<dyn RealizedRepository>,
        transactions: Arc<dyn Transactions>,
    ) -> Self {
        Self {
            budgets,
            accounts,
            realized,
            transactions,
        }
    }

    /// O orçamento de `year`; sem um gravado, um vazio.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn budget(&self, year: i32) -> AccountingResult<Budget> {
        Ok(self
            .budgets
            .annual(year)?
            .unwrap_or_else(|| Budget::empty(year)))
    }

    /// Grava `items` como o orçamento de `year`, no lugar do anterior, numa transação.
    ///
    /// # Errors
    /// `Validation` ([`YEAR_KEY`]) para um ano fora da faixa; `BusinessRule` para um valor não positivo, grande demais,
    /// repetido ou de conta que o orçamento não planeja; falha de infraestrutura.
    pub fn save(&self, year: i32, items: Vec<BudgetItem>) -> AccountingResult<Budget> {
        if !(YEAR_MIN..=YEAR_MAX).contains(&year) {
            return Err(BusinessError::validation(
                YEAR_KEY,
                args![YEAR_MIN, YEAR_MAX],
            ));
        }
        self.check(&items)?;
        let budget = Budget { year, items };
        in_transaction(self.transactions.as_ref(), || self.budgets.store(&budget))?;
        Ok(budget)
    }

    fn check(&self, items: &[BudgetItem]) -> AccountingResult<()> {
        if items.iter().any(|item| !item.amount.is_positive()) {
            return Err(BusinessError::business_rule(NOT_POSITIVE_KEY, args![]));
        }
        let max = amount_max();
        if items.iter().any(|item| item.amount.minor() > max.minor()) {
            return Err(BusinessError::business_rule(
                TOO_LARGE_KEY,
                args![max.plain()],
            ));
        }
        let mut planned = HashSet::new();
        if !items
            .iter()
            .all(|item| planned.insert((item.account.as_str(), item.month)))
        {
            return Err(BusinessError::business_rule(REPEATED_KEY, args![]));
        }
        let mut seen = HashSet::new();
        let distinct: Vec<&str> = items
            .iter()
            .map(|item| item.account.as_str())
            .filter(|account| seen.insert(*account))
            .collect();
        let found = self.accounts.find_all(&distinct)?;
        for id in distinct {
            let plannable = match found.get(id) {
                Some(account) if plans(account) => self.accounts.children(account)?.is_empty(),
                _ => false,
            };
            if !plannable {
                return Err(BusinessError::business_rule(ACCOUNT_KEY, args![id]));
            }
        }
        Ok(())
    }

    /// O que cada conta de receita e despesa, das raízes às folhas, realizou em cada mês de `year`, pelo id: o seu
    /// próprio líquido, lido como o extrato o lê, mais o das contas abaixo dela.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn realized(&self, year: i32) -> AccountingResult<HashMap<String, Vec<MonetaryAmount>>> {
        let roots: Vec<Account> = self
            .accounts
            .roots()?
            .into_iter()
            .filter(|root| root.kind.evolution)
            .collect();
        let ordered = self.accounts.chart_of(&roots)?;
        let months = usize::from(MONTHS);
        let mut values: HashMap<String, Vec<MonetaryAmount>> = ordered
            .iter()
            .map(|account| (account.id.clone(), vec![MonetaryAmount::ZERO; months]))
            .collect();
        let by_id: HashMap<&str, &Account> = ordered
            .iter()
            .map(|account| (account.id.as_str(), account))
            .collect();
        for net in self.realized.monthly(year)? {
            // uma conta fora do relatório (de ativo, por exemplo) não conta
            let Some(account) = by_id.get(net.account.as_str()) else {
                continue;
            };
            let effect = if account.accounting().reversed {
                net.net.negate()
            } else {
                net.net
            };
            if let Some(slot) = values
                .get_mut(&account.id)
                .and_then(|own| own.get_mut(usize::from(net.month).wrapping_sub(1)))
            {
                *slot = *slot + effect;
            }
        }
        // em profundidade: lida de trás para a frente, toda conta vem antes do pai
        for account in ordered.iter().rev() {
            let Some(parent) = account.parent() else {
                continue;
            };
            let own = values[&account.id].clone();
            if let Some(above) = values.get_mut(&parent.id) {
                for (sum, value) in above.iter_mut().zip(own) {
                    *sum = *sum + value;
                }
            }
        }
        Ok(values)
    }
}

/// Os orçamentos seguem uma conta excluída (`BudgetAccountRebased`): quando um orçamento planeja a conta para onde
/// foram os lançamentos ([`plans`]), o que os orçamentos planejam para as contas excluídas vai para ela também; senão,
/// sai com elas.
#[derive(Clone)]
pub struct BudgetAccountRebased {
    budgets: Arc<dyn BudgetRepository>,
}

impl BudgetAccountRebased {
    /// Sobre os orçamentos.
    pub fn new(budgets: Arc<dyn BudgetRepository>) -> Self {
        Self { budgets }
    }
}

impl AccountRebased for BudgetAccountRebased {
    fn rebased(&self, accounts: &[Account], into: &Account) -> AccountingResult<()> {
        if plans(into) {
            self.budgets.rebase(accounts, into)
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dracma_accounting::domain::{AccountNature, AccountType};
    use std::sync::Mutex;

    fn kind(code: &str, evolution: bool, reversed: bool) -> AccountType {
        AccountType {
            code: code.to_owned(),
            nature: AccountNature {
                code: "ACCOUNTING".to_owned(),
                financial: false,
            },
            order: 1,
            allow_statement: false,
            reversed,
            balance_sheet: false,
            default_statement: false,
            evolution,
            revenue: false,
        }
    }

    #[derive(Default)]
    struct Rebases(Mutex<Vec<String>>);

    impl BudgetRepository for Rebases {
        fn annual(&self, _: i32) -> AccountingResult<Option<Budget>> {
            Ok(None)
        }
        fn store(&self, _: &Budget) -> AccountingResult<()> {
            Ok(())
        }
        fn rebase(&self, accounts: &[Account], into: &Account) -> AccountingResult<()> {
            self.0
                .lock()
                .unwrap()
                .push(format!("{}>{}", accounts.len(), into.name));
            Ok(())
        }
    }

    #[test]
    fn only_an_account_a_budget_plans_takes_what_the_budgets_plan() {
        let rebases = Arc::new(Rebases::default());
        let listener = BudgetAccountRebased::new(rebases.clone());
        let expenses = Account::new("e", "EXPENSE", kind("EXPENSE", true, false), None);
        let food = Account::new("f", "Comida", kind("EXPENSE", true, false), Some(expenses));
        let assets = Account::new("a", "ASSET", kind("ASSET", false, false), None);
        let safe = Account::new("s", "Cofre", kind("ASSET", false, false), Some(assets));

        listener
            .rebased(std::slice::from_ref(&safe), &food)
            .unwrap();
        listener
            .rebased(std::slice::from_ref(&food), &safe)
            .unwrap();
        assert_eq!(*rebases.0.lock().unwrap(), vec!["1>Comida".to_owned()]);
    }
}
