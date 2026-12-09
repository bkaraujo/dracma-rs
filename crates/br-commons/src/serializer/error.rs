//! O erro do serializador.

use crate::locale::{ErrorKey, Errors, Value};
use std::fmt::{self, Display};

/// O que falhou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    /// Texto, valor ou argumento inválido (`IllegalArgumentException`): a mensagem diz onde.
    Invalid,
    /// Eventos fora de ordem: defeito de quem emite (`IllegalStateException`).
    State,
}

/// Erro de leitura, escrita ou binding; a mensagem vem localizada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SerializerError {
    kind: ErrorKind,
    message: String,
}

/// `Result` do serializador.
pub type Result<T> = std::result::Result<T, SerializerError>;

impl SerializerError {
    /// Erro de entrada inválida com a mensagem `key`.
    pub fn invalid(key: ErrorKey, args: &[Value]) -> Self {
        Self {
            kind: ErrorKind::Invalid,
            message: Errors::message(key, args).value().to_owned(),
        }
    }

    /// Erro de entrada inválida com texto já pronto.
    pub fn invalid_text(message: impl Into<String>) -> Self {
        Self {
            kind: ErrorKind::Invalid,
            message: message.into(),
        }
    }

    /// Eventos fora de ordem (`processorOutOfOrder`).
    pub fn out_of_order(event: &str) -> Self {
        Self {
            kind: ErrorKind::State,
            message: Errors::message(ErrorKey::ProcessorOutOfOrder, &[event.into()])
                .value()
                .to_owned(),
        }
    }

    /// O tipo do erro.
    pub fn kind(&self) -> ErrorKind {
        self.kind
    }

    /// A mensagem.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl Display for SerializerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for SerializerError {}
