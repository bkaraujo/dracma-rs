//! Adaptadores: repositórios PostgreSQL via `br_commons`.

mod account_type;
mod ledger;
mod settings;
mod transactions;

pub use account_type::SqlAccountTypeRepository;
pub use ledger::SqlLedgerRepository;
pub use settings::SqlSettingsRepository;
pub use transactions::SqlTransactions;

use br_commons::business::BusinessError;
use br_commons::persistence::sql::SqlError;

/// Falha de SQL como erro de infraestrutura (texto já localizado pelo driver).
pub(crate) fn infrastructure(error: SqlError) -> BusinessError {
    BusinessError::Infrastructure(error.to_string())
}

#[cfg(test)]
pub(crate) mod testing;
