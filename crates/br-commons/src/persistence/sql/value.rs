//! Valores SQL e linhas de resultado. Parâmetros e resultados trafegam em formato texto; o tipo do resultado vem do OID
//! da coluna (`char`, `varchar`, `numeric`, `date`, `timestamp` e os numéricos comuns; o resto vira texto).

use super::error::{SqlError, SqlResult};
use crate::chrono::{Date, DateTime};
use std::sync::Arc;

const BOOL: u32 = 16;
const BYTEA: u32 = 17;
const INT8: u32 = 20;
const INT2: u32 = 21;
const INT4: u32 = 23;
const FLOAT4: u32 = 700;
const FLOAT8: u32 = 701;
const NUMERIC: u32 = 1700;
const DATE: u32 = 1082;
const TIMESTAMP: u32 = 1114;
const TIMESTAMPTZ: u32 = 1184;

/// Um valor de parâmetro ou de coluna.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Value {
    /// `NULL`.
    #[default]
    Null,
    /// `boolean`.
    Bool(bool),
    /// `smallint`, `integer`, `bigint`.
    Int(i64),
    /// `real`, `double precision`.
    Float(f64),
    /// `numeric`, nos dígitos decimais exatos (sem perda).
    Numeric(String),
    /// `char`, `varchar`, `text` e os tipos sem tratamento próprio (uuid, json...).
    Text(String),
    /// `date`.
    Date(Date),
    /// `timestamp` (e `timestamptz`, lido em UTC).
    Timestamp(DateTime),
    /// `bytea`.
    Bytes(Vec<u8>),
}

impl Value {
    /// Se é `NULL`.
    pub fn is_null(&self) -> bool {
        matches!(self, Value::Null)
    }

    /// A forma texto enviada ao servidor; `None` para `NULL`.
    pub(crate) fn encode(&self) -> Option<String> {
        Some(match self {
            Value::Null => return None,
            Value::Bool(value) => (if *value { "t" } else { "f" }).to_owned(),
            Value::Int(value) => value.to_string(),
            Value::Float(value) => value.to_string(),
            Value::Numeric(text) | Value::Text(text) => text.clone(),
            Value::Date(date) => date.to_string(),
            Value::Timestamp(at) => format!(
                "{} {:02}:{:02}:{:02}.{:06}",
                at.date(),
                at.hour(),
                at.minute(),
                at.second(),
                at.nanos() / 1000
            ),
            Value::Bytes(bytes) => format!("\\x{}", crate::crypto::hex(bytes)),
        })
    }

    /// Lê o texto de uma coluna de tipo `oid`.
    pub(crate) fn decode(oid: u32, bytes: &[u8]) -> SqlResult<Value> {
        let text =
            std::str::from_utf8(bytes).map_err(|_| SqlError::new("invalid UTF-8 in result"))?;
        let bad = || SqlError::new(format!("invalid value for type {oid}: {text}"));
        Ok(match oid {
            BOOL => Value::Bool(text == "t"),
            INT2 | INT4 | INT8 => Value::Int(text.parse().map_err(|_| bad())?),
            FLOAT4 | FLOAT8 => Value::Float(text.parse().map_err(|_| bad())?),
            NUMERIC => Value::Numeric(text.to_owned()),
            DATE => Value::Date(Date::parse_iso(text).ok_or_else(bad)?),
            TIMESTAMP | TIMESTAMPTZ => Value::Timestamp(parse_timestamp(text).ok_or_else(bad)?),
            BYTEA => Value::Bytes(parse_bytea(text).ok_or_else(bad)?),
            _ => Value::Text(text.to_owned()),
        })
    }
}

/// `yyyy-MM-dd HH:mm:ss[.ffffff][+00]`.
fn parse_timestamp(text: &str) -> Option<DateTime> {
    let date = Date::parse_iso(text.get(0..10)?)?;
    let time = text.get(11..)?;
    let clock = time.get(0..8)?;
    let (hour, minute, second) = (clock.get(0..2)?, clock.get(3..5)?, clock.get(6..8)?);
    let rest = time.get(8..)?;
    let nanos = match rest.strip_prefix('.') {
        Some(fraction) => {
            let digits: String = fraction.chars().take_while(char::is_ascii_digit).collect();
            let padded = format!("{digits:0<9}");
            padded.get(0..9)?.parse().ok()?
        }
        None => 0,
    };
    DateTime::new(
        date,
        hour.parse().ok()?,
        minute.parse().ok()?,
        second.parse().ok()?,
        nanos,
    )
}

fn parse_bytea(text: &str) -> Option<Vec<u8>> {
    let hex = text.strip_prefix("\\x")?;
    if !hex.len().is_multiple_of(2) {
        return None;
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok())
        .collect()
}

macro_rules! from_int {
    ($($type:ty),*) => {$(
        impl From<$type> for Value {
            fn from(value: $type) -> Self { Value::Int(i64::from(value)) }
        }
    )*};
}
from_int!(i8, i16, i32, i64, u8, u16, u32);

impl From<bool> for Value {
    fn from(value: bool) -> Self {
        Value::Bool(value)
    }
}
impl From<f64> for Value {
    fn from(value: f64) -> Self {
        Value::Float(value)
    }
}
impl From<&str> for Value {
    fn from(value: &str) -> Self {
        Value::Text(value.to_owned())
    }
}
impl From<String> for Value {
    fn from(value: String) -> Self {
        Value::Text(value)
    }
}
impl From<Date> for Value {
    fn from(value: Date) -> Self {
        Value::Date(value)
    }
}
impl From<DateTime> for Value {
    fn from(value: DateTime) -> Self {
        Value::Timestamp(value)
    }
}
impl<T: Into<Value>> From<Option<T>> for Value {
    fn from(value: Option<T>) -> Self {
        value.map_or(Value::Null, Into::into)
    }
}

/// Converte um [`Value`] não nulo (ou nulo, para `Option`) no tipo Rust pedido.
pub trait FromValue: Sized {
    /// A conversão.
    ///
    /// # Errors
    /// Valor `NULL` ou de outro tipo.
    fn from_value(value: &Value) -> SqlResult<Self>;
}

fn mismatch<T>(value: &Value, wanted: &str) -> SqlResult<T> {
    Err(SqlError::new(format!("expected {wanted}, found {value:?}")))
}

impl FromValue for i64 {
    fn from_value(value: &Value) -> SqlResult<Self> {
        match value {
            Value::Int(number) => Ok(*number),
            other => mismatch(other, "integer"),
        }
    }
}
impl FromValue for i32 {
    fn from_value(value: &Value) -> SqlResult<Self> {
        i32::try_from(i64::from_value(value)?).map_err(|_| SqlError::new("integer out of range"))
    }
}
impl FromValue for f64 {
    fn from_value(value: &Value) -> SqlResult<Self> {
        match value {
            Value::Float(number) => Ok(*number),
            Value::Int(number) => Ok(*number as f64),
            Value::Numeric(text) => text.parse().map_err(|_| SqlError::new("invalid numeric")),
            other => mismatch(other, "float"),
        }
    }
}
impl FromValue for bool {
    fn from_value(value: &Value) -> SqlResult<Self> {
        match value {
            Value::Bool(flag) => Ok(*flag),
            other => mismatch(other, "boolean"),
        }
    }
}
impl FromValue for String {
    fn from_value(value: &Value) -> SqlResult<Self> {
        match value {
            Value::Text(text) | Value::Numeric(text) => Ok(text.clone()),
            other => mismatch(other, "text"),
        }
    }
}
impl FromValue for Date {
    fn from_value(value: &Value) -> SqlResult<Self> {
        match value {
            Value::Date(date) => Ok(*date),
            other => mismatch(other, "date"),
        }
    }
}
impl FromValue for DateTime {
    fn from_value(value: &Value) -> SqlResult<Self> {
        match value {
            Value::Timestamp(at) => Ok(*at),
            other => mismatch(other, "timestamp"),
        }
    }
}
impl<T: FromValue> FromValue for Option<T> {
    fn from_value(value: &Value) -> SqlResult<Self> {
        if value.is_null() {
            Ok(None)
        } else {
            T::from_value(value).map(Some)
        }
    }
}

/// Nome e tipo de uma coluna do resultado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Column {
    pub(crate) name: String,
    pub(crate) oid: u32,
}

impl Column {
    /// O nome (o PostgreSQL devolve minúsculas para identificadores sem aspas).
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Uma linha de resultado.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    columns: Arc<Vec<Column>>,
    values: Vec<Value>,
}

impl Row {
    pub(crate) fn new(columns: Arc<Vec<Column>>, values: Vec<Value>) -> Self {
        Self { columns, values }
    }

    /// As colunas.
    pub fn columns(&self) -> &[Column] {
        &self.columns
    }

    /// O valor da coluna `name` (sem diferenciar maiúsculas).
    ///
    /// # Errors
    /// Coluna inexistente.
    pub fn value(&self, name: &str) -> SqlResult<&Value> {
        self.columns
            .iter()
            .position(|column| column.name.eq_ignore_ascii_case(name))
            .and_then(|index| self.values.get(index))
            .ok_or_else(|| SqlError::new(format!("no such column: {name}")))
    }

    /// O valor da coluna de posição `index` (a partir de 0).
    pub fn at(&self, index: usize) -> Option<&Value> {
        self.values.get(index)
    }

    /// A coluna `name` convertida em `T`.
    ///
    /// # Errors
    /// Coluna inexistente, `NULL` (use `Option<T>`) ou de outro tipo.
    pub fn get<T: FromValue>(&self, name: &str) -> SqlResult<T> {
        T::from_value(self.value(name)?)
            .map_err(|error| SqlError::new(format!("column {name}: {error}")))
    }

    /// A coluna de posição `index` convertida em `T`.
    ///
    /// # Errors
    /// Posição inexistente, `NULL` (use `Option<T>`) ou de outro tipo.
    pub fn get_at<T: FromValue>(&self, index: usize) -> SqlResult<T> {
        let value = self
            .values
            .get(index)
            .ok_or_else(|| SqlError::new(format!("no such column: #{index}")))?;
        T::from_value(value).map_err(|error| SqlError::new(format!("column #{index}: {error}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row() -> Row {
        let columns = Arc::new(vec![
            Column {
                name: "id".into(),
                oid: INT8,
            },
            Column {
                name: "note".into(),
                oid: 25,
            },
        ]);
        Row::new(columns, vec![Value::Int(7), Value::Null])
    }

    #[test]
    fn decodes_by_oid() {
        assert_eq!(Value::decode(INT4, b"-12").unwrap(), Value::Int(-12));
        assert_eq!(Value::decode(BOOL, b"t").unwrap(), Value::Bool(true));
        assert_eq!(
            Value::decode(NUMERIC, b"123.4500").unwrap(),
            Value::Numeric("123.4500".into())
        );
        assert_eq!(
            Value::decode(1042, b"ab  ").unwrap(),
            Value::Text("ab  ".into())
        );
        assert_eq!(
            Value::decode(DATE, b"2024-02-29").unwrap(),
            Value::Date(Date::new(2024, 2, 29).unwrap())
        );
        let at = DateTime::new(Date::new(2024, 2, 29).unwrap(), 13, 4, 5, 123_456_000).unwrap();
        assert_eq!(
            Value::decode(TIMESTAMP, b"2024-02-29 13:04:05.123456").unwrap(),
            Value::Timestamp(at)
        );
        assert_eq!(
            Value::decode(TIMESTAMPTZ, b"2024-02-29 13:04:05.123456+00").unwrap(),
            Value::Timestamp(at)
        );
        assert_eq!(
            Value::decode(BYTEA, b"\\x00ff").unwrap(),
            Value::Bytes(vec![0, 255])
        );
        assert!(Value::decode(INT4, b"x").is_err());
        assert!(Value::decode(DATE, b"infinity").is_err());
    }

    #[test]
    fn encodes_as_text() {
        let at = DateTime::new(Date::new(2024, 2, 29).unwrap(), 1, 2, 3, 4_000).unwrap();
        assert_eq!(
            Value::Timestamp(at).encode().as_deref(),
            Some("2024-02-29 01:02:03.000004")
        );
        assert_eq!(Value::from(true).encode().as_deref(), Some("t"));
        assert_eq!(Value::from(None::<i32>).encode(), None);
        assert_eq!(
            Value::Bytes(vec![1, 171]).encode().as_deref(),
            Some("\\x01ab")
        );
    }

    #[test]
    fn rows_convert_columns() {
        let row = row();
        assert_eq!(row.get::<i64>("ID").unwrap(), 7);
        assert_eq!(row.get::<Option<String>>("note").unwrap(), None);
        assert!(row.get::<String>("note").is_err());
        assert!(row.get::<i64>("missing").is_err());
        assert_eq!(row.get_at::<i32>(0).unwrap(), 7);
    }
}
