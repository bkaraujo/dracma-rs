//! [`Transactions`] sobre o [`DataSource`]: transação por thread, aninhada participa da aberta.

use crate::app::Transactions;
use crate::domain::AccountingResult;
use br_commons::business::BusinessError;
use br_commons::persistence::sql::DataSource;

/// As transações do banco.
#[derive(Clone)]
pub struct SqlTransactions {
    database: DataSource,
}

impl SqlTransactions {
    /// Sobre `database`.
    pub fn new(database: DataSource) -> Self {
        Self { database }
    }
}

impl Transactions for SqlTransactions {
    fn run(&self, work: &mut dyn FnMut() -> AccountingResult<()>) -> AccountingResult<()> {
        self.database
            .in_transaction::<(), TxError>(|| work().map_err(TxError::Business))
            .map_err(|error| match error {
                TxError::Business(error) => error,
                TxError::Sql(error) => super::infrastructure(error),
            })
    }
}

enum TxError {
    Business(BusinessError),
    Sql(br_commons::persistence::sql::SqlError),
}

impl From<br_commons::persistence::sql::SqlError> for TxError {
    fn from(error: br_commons::persistence::sql::SqlError) -> Self {
        Self::Sql(error)
    }
}
