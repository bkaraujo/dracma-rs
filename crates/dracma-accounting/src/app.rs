//! Casos de uso.

mod account;
mod ledger;
mod report;
mod settings;
mod statement;
mod transaction;
mod transactions;

pub use account::{
    AccountRules, AccountUseCase, CLOSED_KEY, GROUP_NOT_ACCOUNTING_KEY, LedgerAccountRules,
    NAME_DUPLICATE_KEY, NAME_MIN_LENGTH, NAME_MIN_LENGTH_KEY, NOT_FOUND_KEY, PARENT_CYCLE_KEY,
    PARENT_NOT_ACCOUNTING_KEY, PARENT_REQUIRED_KEY, REBASE_INACTIVE_KEY, REBASE_NOT_LEDGER_KEY,
    REBASE_REQUIRED_KEY, REBASE_WITHIN_KEY, ROOT_NOT_DELETABLE_KEY, stored,
};
pub use ledger::{LedgerUseCase, ROOT_NOT_INACTIVABLE_KEY};
pub use report::{NetWorthUseCase, ReportUseCase, SPAN_KEY as REPORT_SPAN_KEY};
pub use settings::{MAX_SECONDS, MIN_SECONDS, SettingsUseCase};
pub use statement::{NOT_ALLOWED_KEY as STATEMENT_NOT_ALLOWED_KEY, StatementUseCase};
pub use transaction::{
    InstallmentPlan, InstallmentUpdateSpec, ItemRefund, LedgerTransactionRules,
    TransactionCreateSpec, TransactionReverseSpec, TransactionRules, TransactionUpdateSpec,
    TransactionUseCase,
};
pub use transactions::{Transactions, in_transaction};
