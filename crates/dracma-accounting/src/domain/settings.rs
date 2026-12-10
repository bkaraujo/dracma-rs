//! As configurações da interface (`Settings`): cada uma um tempo, guardado como texto sob o seu nome.

use super::AccountingResult;
use std::collections::BTreeMap;

/// Uma configuração e o valor que vale quando nada foi guardado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    /// Quanto tempo um aviso fica na tela.
    DurationToast,
    /// Quanto tempo a linha recém-editada de uma tabela fica marcada.
    DurationHighlight,
}

impl Setting {
    /// Todas, na ordem do Java.
    pub const ALL: [Self; 2] = [Self::DurationToast, Self::DurationHighlight];

    /// O nome guardado em `configuration.txt_name`.
    pub fn name(self) -> &'static str {
        match self {
            Self::DurationToast => "DURATION_TOAST",
            Self::DurationHighlight => "DURATION_HIGHLIGHT",
        }
    }

    /// O valor quando falta ou não é um tempo aceito.
    pub fn default_value(self) -> &'static str {
        match self {
            Self::DurationToast => "3",
            Self::DurationHighlight => "5",
        }
    }

    /// A configuração de `name`, se há.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|setting| setting.name() == name)
    }
}

/// As configurações: um valor, como texto, sob cada nome.
pub trait SettingsRepository: Send + Sync {
    /// O valor de cada nome guardado.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn values(&self) -> AccountingResult<BTreeMap<String, String>>;

    /// Guarda `value` sob `name`, no lugar do anterior.
    ///
    /// # Errors
    /// Falha de infraestrutura.
    fn store(&self, name: &str, value: &str) -> AccountingResult<()>;
}
