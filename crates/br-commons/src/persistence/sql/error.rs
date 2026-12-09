//! O erro do driver: texto (já localizado quando vem da biblioteca) e, quando o servidor informa, o SQLSTATE.

use crate::locale::{ErrorKey, Errors, Value};
use std::fmt;

/// Falha de conexão, protocolo ou SQL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SqlError {
    message: String,
    code: Option<String>,
}

/// Resultado das operações SQL.
pub type SqlResult<T> = Result<T, SqlError>;

impl SqlError {
    /// Erro só com texto.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            code: None,
        }
    }

    /// Erro do servidor, com o SQLSTATE (ex.: `23505`).
    pub fn with_code(message: impl Into<String>, code: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            code: Some(code.into()),
        }
    }

    /// Erro com a mensagem da biblioteca para `key`.
    pub fn localized(key: ErrorKey, args: &[Value]) -> Self {
        Self::new(Errors::message(key, args).value())
    }

    /// O texto.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// O SQLSTATE, quando veio do servidor.
    pub fn code(&self) -> Option<&str> {
        self.code.as_deref()
    }

    /// Violação de unicidade (`23505`).
    pub fn is_unique_violation(&self) -> bool {
        self.code() == Some("23505")
    }
}

impl fmt::Display for SqlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for SqlError {}

impl From<std::io::Error> for SqlError {
    fn from(error: std::io::Error) -> Self {
        Self::new(error.to_string())
    }
}
