//! Tabela `configuration`: uma linha por `txt_name`, o valor em `txt_value`. Guardar apaga a linha do nome e grava a
//! nova, na transação de quem chama.

use crate::domain::{AccountingResult, SettingsRepository};
use br_commons::persistence::sql::DataSource;
use std::collections::BTreeMap;

/// As configurações no PostgreSQL.
#[derive(Clone)]
pub struct SqlSettingsRepository {
    database: DataSource,
}

impl SqlSettingsRepository {
    /// Sobre `database`.
    pub fn new(database: DataSource) -> Self {
        Self { database }
    }
}

impl SettingsRepository for SqlSettingsRepository {
    fn values(&self) -> AccountingResult<BTreeMap<String, String>> {
        let rows = self
            .database
            .query("select txt_name, txt_value from configuration", &[])
            .map_err(super::infrastructure)?;
        rows.iter()
            .map(|row| Ok((row.get_at(0)?, row.get_at(1)?)))
            .collect::<Result<_, _>>()
            .map_err(super::infrastructure)
    }

    fn store(&self, name: &str, value: &str) -> AccountingResult<()> {
        self.database
            .execute(
                "delete from configuration where txt_name = $1",
                &[name.into()],
            )
            .map_err(super::infrastructure)?;
        self.database
            .execute(
                "insert into configuration (txt_name, txt_value) values ($1, $2)",
                &[name.into(), value.into()],
            )
            .map_err(super::infrastructure)
            .map(drop)
    }
}

/// `SettingsUseCaseTest.java`: os tempos na tabela `configuration`, segundos inteiros de 1 a 60.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::SettingsUseCase;
    use crate::infra::SqlTransactions;
    use crate::infra::testing::database_or_skip;
    use std::sync::Arc;

    #[test]
    fn an_update_is_stored_in_seconds() {
        let database = database_or_skip!();
        let repository = Arc::new(SqlSettingsRepository::new(database.clone()));
        let settings =
            SettingsUseCase::new(repository.clone(), Arc::new(SqlTransactions::new(database)));
        assert_eq!(settings.settings("DURATION_TOAST"), Ok("3".to_owned()));

        settings.update("DURATION_TOAST", "10").unwrap();
        settings.update("DURATION_HIGHLIGHT", " 1 ").unwrap();
        assert_eq!(settings.settings("DURATION_TOAST"), Ok("10".to_owned()));
        assert_eq!(settings.settings("DURATION_HIGHLIGHT"), Ok("1".to_owned()));
        assert_eq!(
            repository.values(),
            Ok(BTreeMap::from([
                ("DURATION_HIGHLIGHT".to_owned(), "1".to_owned()),
                ("DURATION_TOAST".to_owned(), "10".to_owned()),
            ]))
        );

        settings.update("DURATION_TOAST", "60").unwrap();
        assert_eq!(settings.settings("DURATION_TOAST"), Ok("60".to_owned()));

        assert!(settings.update("DURATION_HIGHLIGHT", "120").is_err());
        assert_eq!(settings.settings("DURATION_HIGHLIGHT"), Ok("1".to_owned()));
    }
}
