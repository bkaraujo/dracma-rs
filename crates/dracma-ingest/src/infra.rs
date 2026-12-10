//! Adaptadores: os layouts de banco (Santander, BTG, Sicoob, Flash), o leitor de arquivos, os lotes em memória e os
//! repositórios PostgreSQL via `br_commons`.

mod batch;
mod layout;
mod ledger;
mod reader;
mod rule;

pub use batch::MemoryImportBatchRepository;
pub use ledger::SqlImportLedgerRepository;
pub use reader::FileDocumentReader;
pub use rule::SqlCategoryRuleRepository;

use br_commons::business::BusinessError;
use br_commons::chrono::DateTime;
use br_commons::money::MonetaryAmount;
use br_commons::persistence::sql::{Row, SqlError, SqlResult, Value};
use std::time::{SystemTime, UNIX_EPOCH};

/// Falha de SQL como erro de infraestrutura.
pub(crate) fn infrastructure(error: SqlError) -> BusinessError {
    BusinessError::Infrastructure(error.to_string())
}

/// O instante atual em UTC, como o Java grava `tms_*`.
pub(crate) fn now() -> Value {
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    Value::Timestamp(DateTime::from_epoch_seconds(
        i64::try_from(since.as_secs()).unwrap_or(i64::MAX),
        since.subsec_nanos(),
    ))
}

/// Uma coluna `numeric` como valor em reais.
pub(crate) fn amount(row: &Row, column: &str) -> SqlResult<MonetaryAmount> {
    let digits = match row.value(column)? {
        Value::Numeric(digits) | Value::Text(digits) => digits.clone(),
        Value::Int(number) => number.to_string(),
        other => {
            return Err(SqlError::new(format!(
                "{column} is not a number: {other:?}"
            )));
        }
    };
    MonetaryAmount::of(&digits).map_err(|error| SqlError::new(format!("{column}: {error}")))
}

#[cfg(test)]
pub(crate) mod testing;

#[cfg(test)]
mod tests;
