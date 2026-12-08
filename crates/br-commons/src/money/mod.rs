//! Valores monetários (`br.commons.money`): decimal fixo em `i128`, na escala da moeda.
//!
//! Operar duas moedas é bug: os métodos `plus`/`minus` devolvem [`MoneyError::CurrencyMismatch`] e os
//! operadores (`+`, `-`) param o programa. Comparar duas moedas dá `None` em [`PartialOrd`].

mod parser;

pub use parser::{Separators, parse};

use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, Mul, Neg, Sub};

/// Moeda ISO 4217 e suas casas decimais.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Currency {
    code: &'static str,
    digits: u32,
}

impl Currency {
    /// Real.
    pub const BRL: Currency = Currency {
        code: "BRL",
        digits: 2,
    };
    /// Dólar americano.
    pub const USD: Currency = Currency {
        code: "USD",
        digits: 2,
    };
    /// Euro.
    pub const EUR: Currency = Currency {
        code: "EUR",
        digits: 2,
    };
    /// Libra esterlina.
    pub const GBP: Currency = Currency {
        code: "GBP",
        digits: 2,
    };
    /// Franco suíço.
    pub const CHF: Currency = Currency {
        code: "CHF",
        digits: 2,
    };
    /// Peso argentino.
    pub const ARS: Currency = Currency {
        code: "ARS",
        digits: 2,
    };
    /// Iene.
    pub const JPY: Currency = Currency {
        code: "JPY",
        digits: 0,
    };

    const ALL: [Currency; 7] = [
        Self::BRL,
        Self::USD,
        Self::EUR,
        Self::GBP,
        Self::CHF,
        Self::ARS,
        Self::JPY,
    ];

    /// A moeda de código `code`, se conhecida.
    pub fn of(code: &str) -> Option<Currency> {
        Self::ALL.into_iter().find(|currency| currency.code == code)
    }

    /// O código ISO (`BRL`).
    pub fn code(self) -> &'static str {
        self.code
    }

    /// Casas decimais.
    pub fn digits(self) -> u32 {
        self.digits
    }
}

impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code)
    }
}

/// Falha ao criar ou operar valores.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoneyError {
    /// Mais casas decimais do que a moeda tem.
    TooManyDecimals(u32),
    /// Texto que não é valor.
    Invalid(String),
    /// Duas moedas na mesma operação.
    CurrencyMismatch(Currency, Currency),
    /// Divisão em menos de uma parte.
    Parts(usize),
}

impl fmt::Display for MoneyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MoneyError::TooManyDecimals(digits) => {
                write!(f, "Use no máximo {digits} casas decimais.")
            }
            MoneyError::Invalid(text) => write!(f, "Valor inválido: {text}"),
            MoneyError::CurrencyMismatch(a, b) => write!(f, "{a} x {b}"),
            MoneyError::Parts(parts) => write!(f, "parts: {parts}"),
        }
    }
}

impl std::error::Error for MoneyError {}

/// Decimal de texto `-?\d+(\.\d+)?`: (mantissa, escala).
fn decimal(text: &str) -> Option<(i128, u32)> {
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    let valid = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
    if whole.is_empty()
        || !valid(whole)
        || !valid(fraction)
        || (digits.contains('.') && fraction.is_empty())
    {
        return None;
    }
    let mantissa: i128 = format!("{whole}{fraction}").parse().ok()?;
    Some((
        if negative { -mantissa } else { mantissa },
        u32::try_from(fraction.len()).ok()?,
    ))
}

fn pow10(exponent: u32) -> i128 {
    10i128.pow(exponent)
}

/// Valor imutável de uma moeda, na escala dela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MonetaryAmount {
    minor: i128,
    currency: Currency,
}

impl MonetaryAmount {
    /// Zero real.
    pub const ZERO: MonetaryAmount = MonetaryAmount {
        minor: 0,
        currency: Currency::BRL,
    };

    /// O valor em reais de um decimal (`10.50`); zeros à direita não contam como casas.
    pub fn of(text: &str) -> Result<Self, MoneyError> {
        Self::of_in(text, Currency::BRL)
    }

    /// O valor em `currency` de um decimal; zeros à direita não contam como casas.
    pub fn of_in(text: &str, currency: Currency) -> Result<Self, MoneyError> {
        let (mut mantissa, mut scale) =
            decimal(text).ok_or_else(|| MoneyError::Invalid(text.to_owned()))?;
        while scale > currency.digits && mantissa % 10 == 0 {
            mantissa /= 10;
            scale -= 1;
        }
        if scale > currency.digits {
            return Err(MoneyError::TooManyDecimals(currency.digits));
        }
        Ok(Self {
            minor: mantissa * pow10(currency.digits - scale),
            currency,
        })
    }

    /// O valor em reais do menor texto decimal de `value` (`0.1` é `0.1`, não o binário mais próximo).
    pub fn of_f64(value: f64) -> Result<Self, MoneyError> {
        if value.is_finite() {
            Self::of(&value.to_string())
        } else {
            Err(MoneyError::Invalid(value.to_string()))
        }
    }

    /// O valor em reais do menor texto decimal de `value`.
    pub fn of_f32(value: f32) -> Result<Self, MoneyError> {
        if value.is_finite() {
            Self::of(&value.to_string())
        } else {
            Err(MoneyError::Invalid(value.to_string()))
        }
    }

    /// Reais inteiros.
    pub fn of_whole(value: i64) -> Self {
        Self {
            minor: i128::from(value) * pow10(Currency::BRL.digits),
            currency: Currency::BRL,
        }
    }

    /// O valor de `cents` centavos de real.
    pub fn cents(cents: i64) -> Self {
        Self {
            minor: i128::from(cents),
            currency: Currency::BRL,
        }
    }

    /// Zero em `currency`.
    pub fn zero(currency: Currency) -> Self {
        Self { minor: 0, currency }
    }

    fn with(self, minor: i128) -> Self {
        Self {
            minor,
            currency: self.currency,
        }
    }

    fn same(self, other: Self) -> Result<i128, MoneyError> {
        if self.currency == other.currency {
            Ok(other.minor)
        } else {
            Err(MoneyError::CurrencyMismatch(self.currency, other.currency))
        }
    }

    /// Este valor mais `other`.
    pub fn plus(self, other: Self) -> Result<Self, MoneyError> {
        Ok(self.with(self.minor + self.same(other)?))
    }

    /// Este valor menos `other`.
    pub fn minus(self, other: Self) -> Result<Self, MoneyError> {
        Ok(self.with(self.minor - self.same(other)?))
    }

    /// A ordem deste valor e `other`.
    pub fn compare(self, other: Self) -> Result<Ordering, MoneyError> {
        Ok(self.minor.cmp(&self.same(other)?))
    }

    /// Este valor com o sinal trocado.
    pub fn negate(self) -> Self {
        self.with(-self.minor)
    }

    /// Este valor sem sinal.
    pub fn abs(self) -> Self {
        self.with(self.minor.abs())
    }

    /// Este valor vezes `factor`.
    pub fn times(self, factor: i64) -> Self {
        self.with(self.minor * i128::from(factor))
    }

    /// Este valor vezes o decimal `factor` (`0.5`), arredondado meio para cima na escala da moeda.
    pub fn times_decimal(self, factor: &str) -> Result<Self, MoneyError> {
        let (mantissa, scale) =
            decimal(factor).ok_or_else(|| MoneyError::Invalid(factor.to_owned()))?;
        let product = self.minor * mantissa;
        let divisor = pow10(scale);
        let (quotient, remainder) = (product / divisor, product % divisor);
        let away = if remainder.abs() * 2 >= divisor {
            product.signum()
        } else {
            0
        };
        Ok(self.with(quotient + away))
    }

    /// Este valor em `parts` partes de soma exata: a divisão truncada na escala da moeda, o resíduo na primeira e
    /// as outras iguais (200,00 em 3 = 66,68 + 66,66 + 66,66).
    pub fn split(self, parts: usize) -> Result<Vec<Self>, MoneyError> {
        let count = i128::try_from(parts)
            .ok()
            .filter(|&n| n >= 1)
            .ok_or(MoneyError::Parts(parts))?;
        let part = self.minor / count;
        let residue = self.minor - part * count;
        let mut split = vec![self.with(part); parts];
        split[0] = self.with(part + residue);
        Ok(split)
    }

    /// A soma de `amounts`; zero real quando não há nenhum.
    pub fn sum(amounts: impl IntoIterator<Item = Self>) -> Result<Self, MoneyError> {
        amounts.into_iter().try_fold(Self::ZERO, Self::plus)
    }

    /// O sinal: -1, 0 ou 1.
    pub fn signum(self) -> i32 {
        self.minor.signum() as i32
    }

    /// Se é zero.
    pub fn is_zero(self) -> bool {
        self.minor == 0
    }

    /// Se é maior que zero.
    pub fn is_positive(self) -> bool {
        self.minor > 0
    }

    /// Se é menor que zero.
    pub fn is_negative(self) -> bool {
        self.minor < 0
    }

    /// O valor na menor unidade da moeda (centavos, no real).
    pub fn minor(self) -> i128 {
        self.minor
    }

    /// A moeda.
    pub fn currency(self) -> Currency {
        self.currency
    }

    /// O valor decimal sem moeda (`-1234.56`).
    pub fn plain(self) -> String {
        let digits = self.currency.digits;
        let sign = if self.minor < 0 { "-" } else { "" };
        let magnitude = self.minor.unsigned_abs();
        if digits == 0 {
            return format!("{sign}{magnitude}");
        }
        let unit = 10u128.pow(digits);
        format!(
            "{sign}{}.{:0width$}",
            magnitude / unit,
            magnitude % unit,
            width = digits as usize
        )
    }
}

impl PartialOrd for MonetaryAmount {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.compare(*other).ok()
    }
}

/// Texto técnico (`BRL 1234.56`), nunca mostrado em tela.
impl fmt::Display for MonetaryAmount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.currency, self.plain())
    }
}

impl Add for MonetaryAmount {
    type Output = Self;

    /// Soma; duas moedas param o programa (bug).
    fn add(self, other: Self) -> Self {
        assert_eq!(self.currency, other.currency, "duas moedas");
        self.with(self.minor + other.minor)
    }
}

impl Sub for MonetaryAmount {
    type Output = Self;

    /// Subtração; duas moedas param o programa (bug).
    fn sub(self, other: Self) -> Self {
        assert_eq!(self.currency, other.currency, "duas moedas");
        self.with(self.minor - other.minor)
    }
}

impl Neg for MonetaryAmount {
    type Output = Self;

    fn neg(self) -> Self {
        self.negate()
    }
}

impl Mul<i64> for MonetaryAmount {
    type Output = Self;

    fn mul(self, factor: i64) -> Self {
        self.times(factor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cents(values: &[i64]) -> Vec<MonetaryAmount> {
        values.iter().map(|&c| MonetaryAmount::cents(c)).collect()
    }

    #[test]
    fn trailing_zeros_do_not_count_as_decimal_places() {
        assert_eq!(
            MonetaryAmount::of("10.5000"),
            Ok(MonetaryAmount::cents(1050))
        );
        assert_eq!(
            MonetaryAmount::of("10.555"),
            Err(MoneyError::TooManyDecimals(2))
        );
        assert_eq!(MonetaryAmount::of("7"), Ok(MonetaryAmount::of_whole(7)));
        assert_eq!(MonetaryAmount::of_f64(0.1), Ok(MonetaryAmount::cents(10)));
        assert_eq!(MonetaryAmount::of_f32(0.1), Ok(MonetaryAmount::cents(10)));
        assert!(MonetaryAmount::of("1.").is_err() && MonetaryAmount::of(".5").is_err());
        assert!(MonetaryAmount::of_f64(f64::NAN).is_err());
    }

    #[test]
    fn arithmetic_keeps_the_currency_and_the_scale() {
        let amount = MonetaryAmount::cents(150);
        assert_eq!(
            amount.plus(MonetaryAmount::cents(100)),
            Ok(MonetaryAmount::cents(250))
        );
        assert_eq!(
            amount.minus(MonetaryAmount::cents(100)),
            Ok(MonetaryAmount::cents(50))
        );
        assert_eq!(amount.negate(), MonetaryAmount::cents(-150));
        assert_eq!(MonetaryAmount::cents(-150).abs(), amount);
        assert_eq!(amount.times(3), MonetaryAmount::cents(450));
        assert_eq!(amount.times(-1), MonetaryAmount::cents(-150));
        assert_eq!(
            amount + MonetaryAmount::cents(1) - MonetaryAmount::cents(2),
            MonetaryAmount::cents(149)
        );
        assert_eq!(-amount * 2, MonetaryAmount::cents(-300));
        assert_eq!(amount.to_string(), "BRL 1.50");
        assert_eq!(MonetaryAmount::cents(-5).to_string(), "BRL -0.05");
        assert_eq!(
            MonetaryAmount::of_in("1500", Currency::JPY)
                .unwrap()
                .to_string(),
            "JPY 1500"
        );
    }

    #[test]
    fn two_currencies_are_a_bug() {
        let dollars = MonetaryAmount::zero(Currency::USD);
        let mismatch = Err(MoneyError::CurrencyMismatch(Currency::BRL, Currency::USD));
        assert_eq!(MonetaryAmount::ZERO.plus(dollars), mismatch);
        assert_eq!(MonetaryAmount::ZERO.minus(dollars), mismatch);
        assert!(MonetaryAmount::ZERO.compare(dollars).is_err());
        assert_eq!(MonetaryAmount::ZERO.partial_cmp(&dollars), None);
        assert!(std::panic::catch_unwind(|| MonetaryAmount::ZERO + dollars).is_err());
    }

    /// FEAT-04.3
    #[test]
    fn split_puts_the_residue_on_the_first_part_and_keeps_the_others_constant() {
        assert_eq!(
            MonetaryAmount::cents(10_000).split(3),
            Ok(cents(&[3334, 3333, 3333]))
        );
        assert_eq!(
            MonetaryAmount::cents(20_000).split(3),
            Ok(cents(&[6668, 6666, 6666]))
        );
        assert_eq!(
            MonetaryAmount::cents(-10_000).split(3),
            Ok(cents(&[-3334, -3333, -3333]))
        );
        assert_eq!(MonetaryAmount::ZERO.split(0), Err(MoneyError::Parts(0)));
    }

    #[test]
    fn sum_adds_up_and_is_zero_when_there_is_nothing() {
        assert_eq!(
            MonetaryAmount::sum(cents(&[10, 20])),
            Ok(MonetaryAmount::cents(30))
        );
        assert_eq!(MonetaryAmount::sum([]), Ok(MonetaryAmount::ZERO));
    }

    #[test]
    fn times_decimal_rounds_half_up_to_the_scale_of_the_currency() {
        assert_eq!(
            MonetaryAmount::cents(150).times_decimal("0.5"),
            Ok(MonetaryAmount::cents(75))
        );
        assert_eq!(
            MonetaryAmount::cents(25).times_decimal("0.5"),
            Ok(MonetaryAmount::cents(13))
        );
        assert_eq!(
            MonetaryAmount::cents(-25).times_decimal("0.5"),
            Ok(MonetaryAmount::cents(-13))
        );
        assert_eq!(
            MonetaryAmount::cents(24).times_decimal("0.5"),
            Ok(MonetaryAmount::cents(12))
        );
        assert!(MonetaryAmount::cents(1).times_decimal("x").is_err());
    }

    #[test]
    fn signs_and_order() {
        assert_eq!(MonetaryAmount::cents(-3).signum(), -1);
        assert!(MonetaryAmount::ZERO.is_zero());
        assert!(MonetaryAmount::cents(1).is_positive() && MonetaryAmount::cents(-1).is_negative());
        assert!(MonetaryAmount::cents(1) < MonetaryAmount::cents(2));
        assert_eq!(Currency::of("JPY"), Some(Currency::JPY));
        assert_eq!(Currency::of("XXX"), None);
    }
}
