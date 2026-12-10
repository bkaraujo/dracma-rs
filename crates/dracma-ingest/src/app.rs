//! Casos de uso.

mod confirm;
mod history;
mod import;
mod rule;
mod targets;

pub use confirm::{
    CATEGORY_KEY as CONFIRM_CATEGORY_KEY, ImportConfirmation, ImportConfirmed, ImportEntry,
    ImportRefused, LINE_GONE_KEY, NONE_KEY, NOT_NEW_KEY, TARGET_GONE_KEY,
};
pub use history::{effect, value};
pub use import::{ACCOUNT_KEY, BATCH_GONE_KEY, ImportUseCase};
pub use rule::{
    CATEGORY_KEY, CategoryRuleUseCase, PREFIX_LONG_KEY, PREFIX_REPEATED_KEY, PREFIX_REQUIRED_KEY,
    PREFIX_SHORT_KEY, rule_of,
};
pub use targets::{MONTHS, months_before};
