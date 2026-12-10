//! O livro fica aberto até um mês ser fechado; fechar de novo move o mês, e fechar `None` o reabre.

use super::transactions::{Transactions, in_transaction};
use crate::domain::{AccountingResult, LedgerRepository};
use br_commons::chrono::YearMonth;
use std::sync::Arc;

/// O fechamento do livro (`LedgerUseCase`). Nem o fechamento nem a reabertura são recusados.
#[derive(Clone)]
pub struct LedgerUseCase {
    ledger: Arc<dyn LedgerRepository>,
    transactions: Arc<dyn Transactions>,
}

impl LedgerUseCase {
    /// O caso de uso sobre o repositório e a porta de transação.
    pub fn new(ledger: Arc<dyn LedgerRepository>, transactions: Arc<dyn Transactions>) -> Self {
        Self {
            ledger,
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

    /// Fecha até o fim de `period`, ou reabre com `None`, numa transação.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    pub fn close(&self, period: Option<YearMonth>) -> AccountingResult<()> {
        in_transaction(self.transactions.as_ref(), || self.ledger.close(period))
    }
}
