//! O extrato de uma conta e de tudo abaixo dela num mês ou num ano (`StatementUseCase` do Java): os lançamentos do período
//! que as tocam e o saldo antes dele, somado pelo banco conta a conta; os planejados antes dele, somados à parte.

use crate::domain::{
    Account, AccountRepository, AccountingResult, Statement, TransactionRepository,
    statement_effect,
};
use br_commons::args;
use br_commons::business::BusinessError;
use br_commons::chrono::{Date, YearMonth};
use br_commons::money::MonetaryAmount;
use std::collections::HashMap;
use std::sync::Arc;

/// A conta não gera extrato.
pub const NOT_ALLOWED_KEY: &str = "statement.not_allowed";

/// O extrato (`StatementUseCase`).
#[derive(Clone)]
pub struct StatementUseCase {
    accounts: Arc<dyn AccountRepository>,
    transactions: Arc<dyn TransactionRepository>,
}

impl StatementUseCase {
    /// Sobre as contas e os lançamentos.
    pub fn new(
        accounts: Arc<dyn AccountRepository>,
        transactions: Arc<dyn TransactionRepository>,
    ) -> Self {
        Self {
            accounts,
            transactions,
        }
    }

    /// O extrato do mês, só de uma conta cujo tipo gera extrato.
    ///
    /// # Errors
    /// [`NOT_ALLOWED_KEY`], ou falha de infraestrutura.
    pub fn month(&self, account: &Account, month: YearMonth) -> AccountingResult<Statement> {
        self.statement(account, month.first_day(), month.last_day())
    }

    /// O extrato do ano, de janeiro a dezembro, só de uma conta cujo tipo gera extrato.
    ///
    /// # Errors
    /// [`NOT_ALLOWED_KEY`], ou falha de infraestrutura.
    pub fn year(&self, account: &Account, year: i32) -> AccountingResult<Statement> {
        let first = Date::new(year, 1, 1).ok_or_else(not_allowed)?;
        let last = Date::new(year, 12, 31).ok_or_else(not_allowed)?;
        self.statement(account, first, last)
    }

    fn statement(&self, account: &Account, first: Date, last: Date) -> AccountingResult<Statement> {
        let stored = self
            .accounts
            .find(&account.id)?
            .filter(|found| found.kind.allow_statement)
            .ok_or_else(not_allowed)?;
        let scope = self.accounts.subtree(&stored)?;
        let nets = self.transactions.opening(&scope, first)?;
        let lines = self.transactions.touching(&scope, first, last)?;
        Ok(Statement {
            account: account.clone(),
            first,
            last,
            opening: effect(&nets.realized),
            pending: effect(&nets.planned),
            lines,
        })
    }
}

fn not_allowed() -> BusinessError {
    BusinessError::business_rule(NOT_ALLOWED_KEY, args![])
}

/// A soma do efeito de cada líquido no saldo mostrado da sua conta.
fn effect(nets: &HashMap<Account, MonetaryAmount>) -> MonetaryAmount {
    nets.iter()
        .fold(MonetaryAmount::ZERO, |total, (account, net)| {
            total + statement_effect(account, *net)
        })
}
