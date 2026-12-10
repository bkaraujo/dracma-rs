//! Tabela `ledger`: a linha [`LEDGER_ID`], que a V1 grava, cujo `dat_closed_until` é o último dia do mês fechado; nula,
//! o livro está aberto. Fechar e reabrir regravam essa coluna no lugar, na transação de quem chama: a linha fica, pois
//! contas, projetos e orçamentos a referenciam. Um upsert, para que um banco sem a linha ainda feche, nunca em silêncio.

use super::now_utc;
use crate::domain::{AccountingResult, LEDGER_ID, LedgerRepository};
use br_commons::chrono::{Date, YearMonth};
use br_commons::persistence::sql::{DataSource, Value};

/// O livro no PostgreSQL.
#[derive(Clone)]
pub struct SqlLedgerRepository {
    database: DataSource,
}

impl SqlLedgerRepository {
    /// Sobre `database`.
    pub fn new(database: DataSource) -> Self {
        Self { database }
    }
}

impl LedgerRepository for SqlLedgerRepository {
    fn closed_period(&self) -> AccountingResult<Option<YearMonth>> {
        let rows = self
            .database
            .query(
                "select dat_closed_until from ledger where id_ledger = $1",
                &[LEDGER_ID.into()],
            )
            .map_err(super::infrastructure)?;
        let Some(row) = rows.first() else {
            return Ok(None);
        };
        let closed: Option<Date> = row.get_at(0).map_err(super::infrastructure)?;
        Ok(closed.map(Date::year_month))
    }

    fn close(&self, period: Option<YearMonth>) -> AccountingResult<()> {
        let now = Value::Timestamp(now_utc());
        self.database
            .execute(
                "insert into ledger (id_ledger, dat_closed_until, tms_created_at, tms_updated_at) \
                 values ($1, $2, $3, $3) \
                 on conflict (id_ledger) do update \
                 set dat_closed_until = excluded.dat_closed_until, tms_updated_at = excluded.tms_updated_at",
                &[
                    LEDGER_ID.into(),
                    period.map(YearMonth::last_day).into(),
                    now,
                ],
            )
            .map_err(super::infrastructure)
            .map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::LedgerUseCase;
    use crate::infra::testing::database_or_skip;
    use crate::infra::{
        SqlAccountRepository, SqlAccountTypeRepository, SqlTransactionRepository, SqlTransactions,
    };
    use std::sync::Arc;

    /// Quantos livros há e o último dia fechado.
    fn ledgers(database: &DataSource) -> String {
        let rows = database
            .query("select count(*), max(dat_closed_until) from ledger", &[])
            .unwrap();
        let count: i64 = rows[0].get_at(0).unwrap();
        let closed: Option<Date> = rows[0].get_at(1).unwrap();
        format!(
            "{count}|{}",
            closed.map_or("null".to_owned(), |day| day.to_string())
        )
    }

    #[test]
    fn closing_and_opening_rewrite_the_row_of_the_ledger_in_place() {
        let database = database_or_skip!();
        let ledger = SqlLedgerRepository::new(database.clone());
        assert_eq!(ledger.closed_period(), Ok(None));

        ledger.close(YearMonth::new(2026, 10)).unwrap();
        assert_eq!(ledger.closed_period(), Ok(YearMonth::new(2026, 10)));
        assert_eq!(ledgers(&database), "1|2026-10-31");

        ledger.close(YearMonth::new(2026, 11)).unwrap();
        assert_eq!(ledgers(&database), "1|2026-11-30");

        ledger.close(None).unwrap();
        assert_eq!(ledger.closed_period(), Ok(None));
        assert_eq!(ledgers(&database), "1|null");
    }

    #[test]
    fn a_database_without_the_row_still_closes() {
        let database = database_or_skip!();
        database.execute("delete from account", &[]).unwrap();
        database
            .execute(
                "delete from ledger where id_ledger = $1",
                &[LEDGER_ID.into()],
            )
            .unwrap();
        let ledger = SqlLedgerRepository::new(database.clone());
        assert_eq!(ledger.closed_period(), Ok(None));
        ledger.close(YearMonth::new(2026, 2)).unwrap();
        assert_eq!(ledgers(&database), "1|2026-02-28");
    }

    #[test]
    fn the_use_case_closes_in_a_transaction_and_reads_back() {
        let database = database_or_skip!();
        let types = Arc::new(SqlAccountTypeRepository::load(&database).unwrap());
        let accounts: Arc<dyn crate::domain::AccountRepository> =
            Arc::new(SqlAccountRepository::new(database.clone(), types));
        let ledger = LedgerUseCase::new(
            Arc::new(SqlLedgerRepository::new(database.clone())),
            Arc::clone(&accounts),
            Arc::new(SqlTransactionRepository::new(database.clone(), accounts)),
            Arc::new(SqlTransactions::new(database.clone())),
        );
        ledger.close(YearMonth::new(2026, 10)).unwrap();
        assert_eq!(ledger.closed_period(), Ok(YearMonth::new(2026, 10)));
        ledger.close(None).unwrap();
        assert_eq!(ledger.closed_period(), Ok(None));
    }
}
