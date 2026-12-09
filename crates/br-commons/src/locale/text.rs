//! Texto mostrado a uma pessoa (`br.commons.locale.i18n.Text`).
//!
//! Texto de interface só sai de um pacote de mensagens; dado (nome de categoria, descrição de banco) entra por
//! [`Text::data`]. As telas aceitam só `Text`, o que separa, pelo tipo, texto de interface de dado.

use std::fmt;

/// Texto de interface ou dado.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Text {
    value: String,
    data: bool,
}

impl Text {
    /// Um valor da casa ou do banco, mostrado como está.
    pub fn data(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            data: true,
        }
    }

    /// Texto de interface.
    pub fn message(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            data: false,
        }
    }

    /// O texto.
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Se é dado, não texto de interface.
    pub fn is_data(&self) -> bool {
        self.data
    }
}

impl fmt::Display for Text {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.value)
    }
}
