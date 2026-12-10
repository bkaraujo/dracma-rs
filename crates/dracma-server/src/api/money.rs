//! Como dinheiro e dias se escrevem nas telas (`Money`, `Amount`, `Ui.day` do Java), no idioma do processo.

use br_commons::chrono::Date;
use br_commons::json_record;
use br_commons::locale::formats::Formats;
use br_commons::locale::l10n::Locale;
use br_commons::money::{MonetaryAmount, MoneyError};

/// Um valor como o cliente o mostra: `value`, o número que um script lê (`-1234.56`); `text`, com moeda e sinal
/// (`-R$ 1.234,56`); `abs`, sem o sinal; `plain`, como um campo o mostra (`1.234,56`).
pub struct Amount {
    /// O número.
    pub value: String,
    /// Com moeda e sinal.
    pub text: String,
    /// Com moeda, sem sinal.
    pub abs: String,
    /// Sem moeda.
    pub plain: String,
}
json_record!(Amount {
    value,
    text,
    abs,
    plain
});

impl Amount {
    /// `amount` em todas as formas.
    pub fn of(amount: MonetaryAmount) -> Self {
        Self {
            value: amount.plain(),
            text: formatted(amount),
            abs: formatted(amount.abs()),
            plain: plain(amount),
        }
    }
}

fn formats() -> Formats {
    Formats::new(Locale::current())
}

pub(crate) use super::budget::plain;

/// O valor com a moeda (`R$ 1.234,56`).
pub fn formatted(amount: MonetaryAmount) -> String {
    formats().money(amount)
}

/// O valor digitado num campo, no idioma do processo (`1.234,56`).
///
/// # Errors
/// Texto que não é valor.
pub fn parse(text: &str) -> Result<MonetaryAmount, MoneyError> {
    br_commons::money::parse(text, &super::budget::separators())
}

/// O dia nas listas (`05/02/2027`).
pub fn day(date: Date) -> String {
    formats().day_month_year(date)
}
