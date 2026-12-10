//! Adaptadores: repositórios PostgreSQL via `br_commons`.

mod account;
mod account_type;
mod ledger;
mod report;
mod settings;
mod transaction;
mod transactions;

pub use account::SqlAccountRepository;
pub use account_type::SqlAccountTypeRepository;
pub use ledger::SqlLedgerRepository;
pub use report::SqlReportRepository;
pub use settings::SqlSettingsRepository;
pub use transaction::SqlTransactionRepository;
pub use transactions::SqlTransactions;

use br_commons::business::BusinessError;
use br_commons::chrono::DateTime;
use br_commons::persistence::sql::{Row, SqlError, SqlResult, Value};
use std::time::{SystemTime, UNIX_EPOCH};

/// Falha de SQL como erro de infraestrutura (texto já localizado pelo driver).
pub(crate) fn infrastructure(error: SqlError) -> BusinessError {
    BusinessError::Infrastructure(error.to_string())
}

/// O instante atual em UTC, como o Java grava `tms_*` (`LocalDateTime.now(ZoneOffset.UTC)`).
pub(crate) fn now_utc() -> DateTime {
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    DateTime::from_epoch_seconds(
        i64::try_from(since.as_secs()).unwrap_or(i64::MAX),
        since.subsec_nanos(),
    )
}

/// Uma coluna `numeric` inteira (o driver a entrega em dígitos).
pub(crate) fn number(row: &Row, column: &str) -> SqlResult<i32> {
    match row.value(column)? {
        Value::Int(number) => {
            i32::try_from(*number).map_err(|_| SqlError::new(format!("{column} out of range")))
        }
        Value::Numeric(digits) => digits
            .parse()
            .map_err(|_| SqlError::new(format!("{column} is not an integer: {digits}"))),
        other => Err(SqlError::new(format!(
            "{column} is not a number: {other:?}"
        ))),
    }
}

/// Uma coluna `numeric(1)` 0/1.
pub(crate) fn flag(row: &Row, column: &str) -> SqlResult<bool> {
    Ok(number(row, column)? != 0)
}

/// `$first, $first+1, ...`: as marcas de `count` parâmetros.
pub(crate) fn marks(first: usize, count: usize) -> String {
    (first..first + count)
        .map(|index| format!("${index}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Os ids das contas, como parâmetros.
pub(crate) fn ids<'a>(accounts: impl IntoIterator<Item = &'a str>) -> Vec<Value> {
    accounts.into_iter().map(Value::from).collect()
}

#[cfg(test)]
pub(crate) mod testing;

#[cfg(test)]
mod transaction_tests;
