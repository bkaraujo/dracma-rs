//! Erros de domínio (`br.commons.business`).
//!
//! A `key` é chave de tradução, não texto pronto: o texto sai no idioma de quem pergunta (`render`, junto com
//! `locale`, na F1.2), nunca no instante em que o erro nasce. `BusinessException` não existe: o erro é valor e
//! implementa [`std::error::Error`].

use std::fmt;

/// Argumento de uma mensagem de erro; compara por conteúdo.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Arg {
    /// Texto.
    Text(String),
    /// Inteiro.
    Int(i64),
    /// Booleano.
    Bool(bool),
}

impl fmt::Display for Arg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Arg::Text(text) => f.write_str(text),
            Arg::Int(value) => write!(f, "{value}"),
            Arg::Bool(value) => write!(f, "{value}"),
        }
    }
}

impl From<&str> for Arg {
    fn from(value: &str) -> Self {
        Arg::Text(value.to_owned())
    }
}

impl From<String> for Arg {
    fn from(value: String) -> Self {
        Arg::Text(value)
    }
}

impl From<bool> for Arg {
    fn from(value: bool) -> Self {
        Arg::Bool(value)
    }
}

macro_rules! int_arg {
    ($($t:ty),*) => {$(
        impl From<$t> for Arg {
            fn from(value: $t) -> Self {
                Arg::Int(i64::from(value))
            }
        }
    )*};
}

int_arg!(i8, i16, i32, i64, u8, u16, u32);

/// Lista de [`Arg`] de tipos misturados: `args![7, "x"]`.
#[macro_export]
macro_rules! args {
    ($($arg:expr),* $(,)?) => {
        vec![$($crate::business::Arg::from($arg)),*]
    };
}

/// Erro de domínio.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BusinessError {
    /// O que se pediu não existe.
    NotFound {
        /// Chave de tradução.
        key: String,
        /// Argumentos da mensagem.
        args: Vec<Arg>,
    },
    /// Regra de negócio violada.
    BusinessRule {
        /// Chave de tradução.
        key: String,
        /// Argumentos da mensagem.
        args: Vec<Arg>,
    },
    /// Entrada inválida.
    Validation {
        /// Chave de tradução.
        key: String,
        /// Argumentos da mensagem.
        args: Vec<Arg>,
    },
    /// Conflito com o estado atual.
    Conflict {
        /// Chave de tradução.
        key: String,
        /// Argumentos da mensagem.
        args: Vec<Arg>,
    },
    /// Falha fora do domínio, com texto já localizado: não há chave a traduzir.
    Infrastructure(String),
}

impl BusinessError {
    /// [`BusinessError::NotFound`].
    pub fn not_found(key: impl Into<String>, args: Vec<Arg>) -> Self {
        Self::NotFound {
            key: key.into(),
            args,
        }
    }

    /// [`BusinessError::BusinessRule`].
    pub fn business_rule(key: impl Into<String>, args: Vec<Arg>) -> Self {
        Self::BusinessRule {
            key: key.into(),
            args,
        }
    }

    /// [`BusinessError::Validation`].
    pub fn validation(key: impl Into<String>, args: Vec<Arg>) -> Self {
        Self::Validation {
            key: key.into(),
            args,
        }
    }

    /// [`BusinessError::Conflict`].
    pub fn conflict(key: impl Into<String>, args: Vec<Arg>) -> Self {
        Self::Conflict {
            key: key.into(),
            args,
        }
    }

    /// A chave de tradução; em [`BusinessError::Infrastructure`], o próprio texto.
    pub fn key(&self) -> &str {
        match self {
            Self::NotFound { key, .. }
            | Self::BusinessRule { key, .. }
            | Self::Validation { key, .. }
            | Self::Conflict { key, .. } => key,
            Self::Infrastructure(message) => message,
        }
    }

    /// Os argumentos da mensagem.
    pub fn args(&self) -> &[Arg] {
        match self {
            Self::NotFound { args, .. }
            | Self::BusinessRule { args, .. }
            | Self::Validation { args, .. }
            | Self::Conflict { args, .. } => args,
            Self::Infrastructure(_) => &[],
        }
    }

    fn kind(&self) -> &'static str {
        match self {
            Self::NotFound { .. } => "NotFound",
            Self::BusinessRule { .. } => "BusinessRule",
            Self::Validation { .. } => "Validation",
            Self::Conflict { .. } => "Conflict",
            Self::Infrastructure(_) => "Infrastructure",
        }
    }
}

/// Texto técnico (`NotFound[key=k, args=[1, a]]`), para log; a tela usa a mensagem traduzida.
impl fmt::Display for BusinessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Self::Infrastructure(message) = self {
            return f.write_str(message);
        }
        let args = self
            .args()
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        write!(f, "{}[key={}, args=[{args}]]", self.kind(), self.key())
    }
}

impl std::error::Error for BusinessError {}

#[cfg(test)]
mod tests {
    use super::BusinessError;

    /// Regressão (C17): os argumentos comparavam por referência.
    #[test]
    fn args_compare_by_content() {
        assert_eq!(
            BusinessError::not_found("order.missing", args![7, "x"]),
            BusinessError::not_found("order.missing", args![7, "x"])
        );
        assert_ne!(
            BusinessError::validation("k", args![1]),
            BusinessError::validation("k", args![2])
        );
        assert_ne!(
            BusinessError::validation("k", args![1]),
            BusinessError::business_rule("k", args![1])
        );
        assert_eq!(
            BusinessError::not_found("k", args![1, "a"]).to_string(),
            "NotFound[key=k, args=[1, a]]"
        );
    }

    #[test]
    fn infrastructure_is_its_own_text() {
        let error = BusinessError::Infrastructure("porta ocupada".to_owned());
        assert_eq!(error.key(), "porta ocupada");
        assert!(error.args().is_empty());
        assert_eq!(error.to_string(), "porta ocupada");
    }
}
