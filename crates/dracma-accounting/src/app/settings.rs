//! Cada configuração ([`Setting`]) é um tempo em segundos inteiros, de [`MIN_SECONDS`] a [`MAX_SECONDS`], guardado sob o
//! seu nome; a que falta, ou não é um tempo assim, vale o seu [`Setting::default_value`]. Um nome que não é configuração
//! é recusado.

use super::transactions::{Transactions, in_transaction};
use crate::domain::{AccountingResult, Setting, SettingsRepository};
use br_commons::args;
use br_commons::business::BusinessError;
use std::sync::Arc;

/// O menor tempo, em segundos.
pub const MIN_SECONDS: i64 = 1;
/// O maior tempo, em segundos.
pub const MAX_SECONDS: i64 = 60;

const NOT_FOUND_KEY: &str = "settings.not_found";

/// As configurações (`SettingsUseCase`).
#[derive(Clone)]
pub struct SettingsUseCase {
    repository: Arc<dyn SettingsRepository>,
    transactions: Arc<dyn Transactions>,
}

impl SettingsUseCase {
    /// Sobre o repositório e a porta de transação.
    pub fn new(
        repository: Arc<dyn SettingsRepository>,
        transactions: Arc<dyn Transactions>,
    ) -> Self {
        Self {
            repository,
            transactions,
        }
    }

    /// Os segundos guardados de `name`, ou o padrão.
    ///
    /// # Errors
    /// `NotFound` para um nome que não é configuração; falha de infraestrutura.
    pub fn settings(&self, name: &str) -> AccountingResult<String> {
        let setting = setting(name)?;
        let values = self.repository.values()?;
        Ok(values
            .get(setting.name())
            .and_then(|value| seconds(value))
            .map_or_else(
                || setting.default_value().to_owned(),
                |seconds| seconds.to_string(),
            ))
    }

    /// Guarda os segundos de `value` sob `name`, numa transação.
    ///
    /// # Errors
    /// `NotFound` para um nome que não é configuração; `Validation` (`settings.<NAME>.range`) para um tempo fora da faixa
    /// ou não inteiro; falha de infraestrutura.
    pub fn update(&self, name: &str, value: &str) -> AccountingResult<()> {
        let setting = setting(name)?;
        let Some(seconds) = seconds(value) else {
            return Err(BusinessError::validation(
                format!("settings.{}.range", setting.name()),
                args![MIN_SECONDS, MAX_SECONDS],
            ));
        };
        in_transaction(self.transactions.as_ref(), || {
            self.repository.store(setting.name(), &seconds.to_string())
        })
    }
}

fn setting(name: &str) -> AccountingResult<Setting> {
    Setting::named(name).ok_or_else(|| BusinessError::not_found(NOT_FOUND_KEY, args![name]))
}

/// Os segundos inteiros de `text`, de [`MIN_SECONDS`] a [`MAX_SECONDS`].
fn seconds(text: &str) -> Option<i64> {
    text.trim()
        .parse::<i64>()
        .ok()
        .filter(|seconds| (MIN_SECONDS..=MAX_SECONDS).contains(seconds))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    #[derive(Default)]
    struct Memory(Mutex<BTreeMap<String, String>>);

    impl SettingsRepository for Memory {
        fn values(&self) -> AccountingResult<BTreeMap<String, String>> {
            Ok(self.0.lock().unwrap().clone())
        }

        fn store(&self, name: &str, value: &str) -> AccountingResult<()> {
            self.0
                .lock()
                .unwrap()
                .insert(name.to_owned(), value.to_owned());
            Ok(())
        }
    }

    struct Direct;

    impl Transactions for Direct {
        fn run(&self, work: &mut dyn FnMut() -> AccountingResult<()>) -> AccountingResult<()> {
            work()
        }
    }

    fn use_case() -> (SettingsUseCase, Arc<Memory>) {
        let memory = Arc::new(Memory::default());
        (
            SettingsUseCase::new(memory.clone(), Arc::new(Direct)),
            memory,
        )
    }

    #[test]
    fn a_missing_or_wrong_value_holds_the_default() {
        let (settings, memory) = use_case();
        assert_eq!(settings.settings("DURATION_TOAST"), Ok("3".to_owned()));
        memory.store("DURATION_HIGHLIGHT", "abc").unwrap();
        assert_eq!(settings.settings("DURATION_HIGHLIGHT"), Ok("5".to_owned()));
        memory.store("DURATION_HIGHLIGHT", " 9 ").unwrap();
        assert_eq!(settings.settings("DURATION_HIGHLIGHT"), Ok("9".to_owned()));
    }

    #[test]
    fn a_time_out_of_range_is_refused_with_its_bounds() {
        let (settings, memory) = use_case();
        for value in ["0", "61", "1.5", "rápido", ""] {
            assert_eq!(
                settings.update("DURATION_TOAST", value),
                Err(BusinessError::validation(
                    "settings.DURATION_TOAST.range",
                    args![1i64, 60i64]
                ))
            );
        }
        assert!(memory.values().unwrap().is_empty());
        settings.update("DURATION_TOAST", " 10 ").unwrap();
        assert_eq!(memory.values().unwrap()["DURATION_TOAST"], "10");
    }

    #[test]
    fn a_name_that_is_not_a_setting_is_refused() {
        let (settings, _) = use_case();
        let refused = Err(BusinessError::not_found(
            "settings.not_found",
            args!["DURATION_NOTHING"],
        ));
        assert_eq!(settings.settings("DURATION_NOTHING"), refused);
        assert_eq!(settings.update("DURATION_NOTHING", "5"), refused.map(drop));
    }
}
