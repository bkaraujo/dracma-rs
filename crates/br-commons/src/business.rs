//! Erros de domínio (`br.commons.business`).
//!
//! A `key` é chave de tradução, não texto pronto: o texto sai no idioma de quem pergunta ([`BusinessError::render`]),
//! nunca no instante em que o erro nasce. `BusinessException` não existe: o erro é valor e
//! implementa [`std::error::Error`].

use crate::locale::formats::Value;
use crate::locale::i18n;
use crate::locale::l10n::Locale;
use crate::message::Message;
use std::fmt;

/// Evento de negócio: mensagem do [`crate::message::MessageBus`] do grupo `dyn BusinessEvent`, para quem quer ouvir
/// todos. Implemente com [`business_event!`].
pub trait BusinessEvent: Message {}

/// Implementa [`Message`] e [`BusinessEvent`] para `Tipo`, no grupo `dyn BusinessEvent`.
#[macro_export]
macro_rules! business_event {
    ($type:ty) => {
        $crate::message!($type: dyn $crate::business::BusinessEvent);
        impl $crate::business::BusinessEvent for $type {}
    };
}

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

    /// O texto no idioma de quem pergunta; `Infrastructure` já vem localizado.
    pub fn render(&self, locale: Locale) -> String {
        match self {
            Self::Infrastructure(message) => message.clone(),
            _ => i18n::of_in(self.key(), locale, &self.values()),
        }
    }

    /// Como [`BusinessError::render`], no idioma do processo.
    pub fn render_default(&self) -> String {
        self.render(Locale::current())
    }

    /// Registra o texto em `ERROR`. O texto vai como argumento, nunca como formato: pode trazer `%` ou `{}`.
    pub fn to_console(&self) {
        crate::error!("{}", self.render_default());
    }

    fn values(&self) -> Vec<Value> {
        self.args()
            .iter()
            .map(|arg| match arg {
                Arg::Text(text) => Value::Str(text.clone()),
                Arg::Int(value) => Value::Int(*value),
                Arg::Bool(value) => Value::Str(value.to_string()),
            })
            .collect()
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
    use crate::locale::Locale;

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
    fn render_translates_the_key_in_the_locale_of_whoever_asks() {
        use crate::locale::i18n::{self, Source};
        i18n::register(
            "business.test.",
            Source {
                pt_br: "business.test.stock=Estoque de %s: %d unidades",
                en_us: "business.test.stock=Stock of %s: %d units",
            },
        );
        let error = BusinessError::business_rule("business.test.stock", args!["café", 1500]);
        assert_eq!(
            error.render(Locale::PtBr),
            "Estoque de café: 1500 unidades",
            "`%d` sem `,` não agrupa, como no Java"
        );
        assert_eq!(error.render(Locale::EnUs), "Stock of café: 1500 units");
        let unknown = BusinessError::not_found("business.test.nope", args![]);
        assert_eq!(unknown.render(Locale::PtBr), "business.test.nope");
    }

    #[test]
    fn infrastructure_renders_as_is() {
        let error = BusinessError::Infrastructure("porta ocupada 100%".to_owned());
        assert_eq!(error.render(Locale::EnUs), "porta ocupada 100%");
        assert_eq!(error.render_default(), "porta ocupada 100%");
    }

    #[test]
    fn business_event_reaches_group_listeners() {
        use crate::message::{MessageBus, MessageResult};
        use std::sync::Arc;
        use std::sync::atomic::{AtomicUsize, Ordering};

        struct Paid;
        business_event!(Paid);
        let bus = MessageBus::new();
        let seen = Arc::new(AtomicUsize::new(0));
        let seen_in = seen.clone();
        bus.subscribe_group::<dyn super::BusinessEvent>(move |_| {
            seen_in.fetch_add(1, Ordering::SeqCst);
            MessageResult::Consumed
        });
        bus.submit(&Paid);
        assert_eq!(seen.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn infrastructure_is_its_own_text() {
        let error = BusinessError::Infrastructure("porta ocupada".to_owned());
        assert_eq!(error.key(), "porta ocupada");
        assert!(error.args().is_empty());
        assert_eq!(error.to_string(), "porta ocupada");
    }
}
