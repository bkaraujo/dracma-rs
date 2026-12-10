//! Modelo, regras e portas de repositório.

mod account;
mod account_type;
mod ledger;
mod settings;
mod transaction;

pub use account::{Account, AccountRebased, AccountRepository, NobodyListens, depth_first};
pub use account_type::{AccountNature, AccountType, AccountTypeRepository};
pub use ledger::{LEDGER_ID, LedgerRepository};
pub use settings::{Setting, SettingsRepository};
pub use transaction::TransactionRepository;

use br_commons::business::BusinessError;

/// O resultado de toda operação do contexto: erro de domínio ou de infraestrutura como valor.
pub type AccountingResult<T> = Result<T, BusinessError>;
