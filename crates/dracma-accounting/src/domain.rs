//! Modelo, regras e portas de repositório.

mod account;
mod account_type;
pub mod installments;
mod ledger;
mod report;
mod settings;
mod statement;
#[cfg(test)]
pub(crate) mod testing;
mod transaction;

pub use account::{Account, AccountRebased, AccountRepository, NobodyListens, depth_first};
pub use account_type::{AccountNature, AccountType, AccountTypeRepository};
pub use ledger::{LEDGER_ID, LedgerRepository};
pub use report::{
    EvolutionEntry, EvolutionReport, EvolutionRow, MonthlyFlow, MonthlyNet, NetWorthLine,
    NetWorthMonth, NetWorthReport, NetWorthRow, ReportRepository,
};
pub use settings::{Setting, SettingsRepository};
pub use statement::{Opening, Statement};
pub use statement::{effect as statement_effect, value as statement_value};
pub use transaction::{
    ANNOTATION_MAX, DESCRIPTION_MAX, ITEM_MIN, Reversal, Transaction, TransactionNature,
    TransactionRepository, TransactionSplit, amount_max,
};

use br_commons::business::BusinessError;

/// O resultado de toda operação do contexto: erro de domínio ou de infraestrutura como valor.
pub type AccountingResult<T> = Result<T, BusinessError>;
