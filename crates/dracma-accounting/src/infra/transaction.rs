//! Tabelas `transaction` e `transaction_split`: o que o plano de contas pergunta dos lançamentos. Uma perna conta no dia
//! da sua parcela, ou no da compra quando paga de uma vez.

use super::{ids, infrastructure, marks, now_utc};
use crate::domain::{Account, AccountingResult, TransactionRepository};
use br_commons::chrono::Date;
use br_commons::persistence::sql::{DataSource, Value};

/// O dia em que uma perna conta.
const EFFECTIVE: &str = "coalesce(s.dat_installment_due, t.dat_posted_on)";

/// Os lançamentos no PostgreSQL.
#[derive(Clone)]
pub struct SqlTransactionRepository {
    database: DataSource,
}

impl SqlTransactionRepository {
    /// Sobre `database`.
    pub fn new(database: DataSource) -> Self {
        Self { database }
    }
}

impl TransactionRepository for SqlTransactionRepository {
    fn count(&self, accounts: &[Account]) -> AccountingResult<i64> {
        if accounts.is_empty() {
            return Ok(0);
        }
        let sql = format!(
            "select count(distinct cod_transaction) from transaction_split where cod_account in ({})",
            marks(1, accounts.len())
        );
        let rows = self
            .database
            .query(
                &sql,
                &ids(accounts.iter().map(|account| account.id.as_str())),
            )
            .map_err(infrastructure)?;
        rows[0].get_at(0).map_err(infrastructure)
    }

    fn latest(&self, accounts: &[Account], last: Date) -> AccountingResult<Option<Date>> {
        if accounts.is_empty() {
            return Ok(None);
        }
        let sql = format!(
            "select max({EFFECTIVE}) from transaction t join transaction_split s on s.cod_transaction = t.id_transaction \
             where s.cod_account in ({}) and {EFFECTIVE} <= ${}",
            marks(1, accounts.len()),
            accounts.len() + 1
        );
        let mut params = ids(accounts.iter().map(|account| account.id.as_str()));
        params.push(Value::Date(last));
        let rows = self.database.query(&sql, &params).map_err(infrastructure)?;
        rows[0].get_at(0).map_err(infrastructure)
    }

    /// No lugar, pois só a conta da perna muda: o resto da perna e do lançamento fica.
    fn rebase(&self, accounts: &[Account], into: &Account) -> AccountingResult<()> {
        if accounts.is_empty() {
            return Ok(());
        }
        let sql = format!(
            "update transaction_split set cod_account = $1, tms_updated_at = $2 where cod_account in ({})",
            marks(3, accounts.len())
        );
        let mut params = vec![Value::from(into.id.as_str()), Value::Timestamp(now_utc())];
        params.extend(ids(accounts.iter().map(|account| account.id.as_str())));
        self.database
            .execute(&sql, &params)
            .map_err(infrastructure)
            .map(drop)
    }
}
