//! Adaptadores: repositórios PostgreSQL via `br_commons`.

mod budget;
mod realized;

pub use budget::SqlBudgetRepository;
pub use realized::SqlRealizedRepository;

use br_commons::business::BusinessError;
use br_commons::money::MonetaryAmount;
use br_commons::persistence::sql::SqlError;

/// Falha de SQL como erro de infraestrutura (texto já localizado pelo driver).
pub(crate) fn infrastructure(error: SqlError) -> BusinessError {
    BusinessError::Infrastructure(error.to_string())
}

/// Um valor lido como texto (`cast(... as text)`) do `numeric(12, 2)`.
pub(crate) fn amount(text: &str) -> Result<MonetaryAmount, BusinessError> {
    MonetaryAmount::of(text.trim())
        .map_err(|error| BusinessError::Infrastructure(format!("{text}: {error}")))
}

/// `$first, $first+1, ...`: as marcas de `count` parâmetros.
pub(crate) fn marks(first: usize, count: usize) -> String {
    (first..first + count)
        .map(|index| format!("${index}"))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
pub(crate) mod testing;
