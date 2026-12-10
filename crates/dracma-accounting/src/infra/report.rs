//! As somas dos relatórios, lidas das pernas de `transaction_split` (`s`) junto ao seu `transaction` (`t`), como o
//! `ReportJDBCRepository` e o `NetWorthJDBCRepository` do Java: cada perna conta no seu dia efetivo, o da parcela ou senão o
//! da compra. Só lê: as escritas das duas tabelas são de [`super::SqlTransactionRepository`].

use super::infrastructure;
use crate::domain::{AccountingResult, LEDGER_ID, MonthlyFlow, MonthlyNet, ReportRepository};
use br_commons::business::BusinessError;
use br_commons::chrono::YearMonth;
use br_commons::money::MonetaryAmount;
use br_commons::persistence::sql::{DataSource, Row, Value};

const EFFECTIVE: &str = "coalesce(s.dat_installment_due, t.dat_posted_on)";
const LEGS: &str = "transaction_split s join transaction t on t.id_transaction = s.cod_transaction";

/// As somas dos relatórios no PostgreSQL.
#[derive(Clone)]
pub struct SqlReportRepository {
    database: DataSource,
}

impl SqlReportRepository {
    /// Sobre `database`.
    pub fn new(database: DataSource) -> Self {
        Self { database }
    }
}

fn amount(row: &Row, column: &str) -> AccountingResult<MonetaryAmount> {
    let text: String = row.get(column).map_err(infrastructure)?;
    MonetaryAmount::of(text.trim())
        .map_err(|error| BusinessError::Infrastructure(format!("{text}: {error}")))
}

fn month(row: &Row) -> AccountingResult<YearMonth> {
    let year: i32 = row.get("num_year").map_err(infrastructure)?;
    let month: i32 = row.get("num_month").map_err(infrastructure)?;
    u8::try_from(month)
        .ok()
        .and_then(|month| YearMonth::new(year, month))
        .ok_or_else(|| BusinessError::Infrastructure(format!("month {year}-{month}")))
}

impl ReportRepository for SqlReportRepository {
    /// Uma `sum` por conta e mês: a coluna já guarda negativo o que sai. As contas vêm de uma subquery, as do livro de
    /// natureza que não é financeira, para que nenhuma lista delas viaje.
    fn monthly(
        &self,
        first: YearMonth,
        last: YearMonth,
        planned: bool,
    ) -> AccountingResult<Vec<MonthlyNet>> {
        let sql = format!(
            "select s.cod_account, cast(extract(year from {EFFECTIVE}) as integer) as num_year, \
             cast(extract(month from {EFFECTIVE}) as integer) as num_month, \
             cast(sum(s.dec_amount) as text) as dec_net from {LEGS} \
             where s.cod_account in (select a.id_account from account a \
             join account_type k on k.txt_code = a.txt_type \
             join account_nature n on n.txt_code = k.txt_nature \
             where a.cod_ledger = $1 and n.flg_financial = 0) \
             and {EFFECTIVE} between $2 and $3{} \
             group by s.cod_account, extract(year from {EFFECTIVE}), extract(month from {EFFECTIVE})",
            if planned {
                ""
            } else {
                " and s.flg_realized = 1"
            }
        );
        let rows = self
            .database
            .query(
                &sql,
                &[
                    LEDGER_ID.into(),
                    Value::Date(first.first_day()),
                    Value::Date(last.last_day()),
                ],
            )
            .map_err(infrastructure)?;
        rows.iter()
            .map(|row| {
                Ok(MonthlyNet {
                    account: row.get("cod_account").map_err(infrastructure)?,
                    month: month(row)?,
                    net: amount(row, "dec_net")?,
                })
            })
            .collect()
    }

    /// Os anos distintos das pernas das contas cujo tipo é linha do relatório.
    fn years(&self, planned: bool) -> AccountingResult<Vec<i32>> {
        let sql = format!(
            "select distinct cast(extract(year from {EFFECTIVE}) as integer) as num_year from {LEGS} \
             join account a on a.id_account = s.cod_account \
             join account_type k on k.txt_code = a.txt_type \
             where a.cod_ledger = $1 and k.flg_evolution = 1{} order by num_year",
            if planned {
                ""
            } else {
                " and s.flg_realized = 1"
            }
        );
        let rows = self
            .database
            .query(&sql, &[LEDGER_ID.into()])
            .map_err(infrastructure)?;
        rows.iter()
            .map(|row| row.get("num_year").map_err(infrastructure))
            .collect()
    }

    fn flows(&self) -> AccountingResult<Vec<MonthlyFlow>> {
        let sql = format!(
            "select s.cod_account, cast(extract(year from {EFFECTIVE}) as integer) as num_year, \
             cast(extract(month from {EFFECTIVE}) as integer) as num_month, \
             cast(sum(case when s.dec_amount > 0 then s.dec_amount else 0 end) as text) as dec_incoming, \
             cast(sum(case when s.dec_amount < 0 then -s.dec_amount else 0 end) as text) as dec_outgoing \
             from {LEGS} join account a on a.id_account = s.cod_account \
             where a.cod_ledger = $1 and s.flg_realized = 1 \
             group by s.cod_account, extract(year from {EFFECTIVE}), extract(month from {EFFECTIVE})"
        );
        let rows = self
            .database
            .query(&sql, &[LEDGER_ID.into()])
            .map_err(infrastructure)?;
        rows.iter()
            .map(|row| {
                Ok(MonthlyFlow {
                    account: row.get("cod_account").map_err(infrastructure)?,
                    month: month(row)?,
                    incoming: amount(row, "dec_incoming")?,
                    outgoing: amount(row, "dec_outgoing")?,
                })
            })
            .collect()
    }
}
