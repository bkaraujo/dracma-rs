//! O livro fica aberto até um mês ser fechado; fechar de novo move o mês, e fechar `None` o reabre. Uma conta inativa
//! ([`Account::frozen`]) não recebe lançamento novo.

use super::account::stored;
use super::transactions::{Transactions, in_transaction};
use crate::domain::{
    Account, AccountRepository, AccountingResult, LedgerRepository, TransactionRepository,
};
use br_commons::args;
use br_commons::business::BusinessError;
use br_commons::chrono::YearMonth;
use std::sync::Arc;

/// Uma raiz não é inativada.
pub const ROOT_NOT_INACTIVABLE_KEY: &str = "account.root.not_inactivable";

/// O fechamento do livro e a inativação das contas (`LedgerUseCase`).
#[derive(Clone)]
pub struct LedgerUseCase {
    ledger: Arc<dyn LedgerRepository>,
    accounts: Arc<dyn AccountRepository>,
    entries: Arc<dyn TransactionRepository>,
    transactions: Arc<dyn Transactions>,
}

impl LedgerUseCase {
    /// O caso de uso sobre os repositórios e a porta de transação.
    pub fn new(
        ledger: Arc<dyn LedgerRepository>,
        accounts: Arc<dyn AccountRepository>,
        entries: Arc<dyn TransactionRepository>,
        transactions: Arc<dyn Transactions>,
    ) -> Self {
        Self {
            ledger,
            accounts,
            entries,
            transactions,
        }
    }

    /// O último mês fechado; `None`, aberto.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn closed_period(&self) -> AccountingResult<Option<YearMonth>> {
        self.ledger.closed_period()
    }

    /// Fecha até o fim de `period`, ou reabre com `None`, numa transação. Nem o fechamento nem a reabertura são recusados.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn close(&self, period: Option<YearMonth>) -> AccountingResult<()> {
        in_transaction(self.transactions.as_ref(), || self.ledger.close(period))
    }

    /// Inativa a conta, e com ela as abaixo dela, ou tira a sua própria inativação. Só a marca da própria conta é
    /// gravada, sobre a conta como está gravada agora; uma raiz nunca é inativada.
    ///
    /// # Errors
    /// Raiz, conta não achada, ou falha de infraestrutura.
    pub fn inactivate(&self, account: &Account, inactive: bool) -> AccountingResult<Account> {
        in_transaction(self.transactions.as_ref(), || {
            let mut account = stored(self.accounts.as_ref(), &account.id)?;
            if account.is_root() {
                return Err(BusinessError::business_rule(
                    ROOT_NOT_INACTIVABLE_KEY,
                    args![],
                ));
            }
            account.inactive = inactive;
            self.accounts.update(&account)
        })
    }

    /// Quantos lançamentos têm uma perna em `account` ou numa conta abaixo dela.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn transactions(&self, account: &Account) -> AccountingResult<i64> {
        self.entries.count(&self.accounts.subtree(account)?)
    }
}
