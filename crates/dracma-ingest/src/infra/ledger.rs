//! A leitura das tabelas `transaction` (`t`) e `transaction_split` (`s`) para a importação (`SqlImportLedgerRepository`),
//! como o `touching` do Java: pela data da compra, a mais recente primeiro, depois a escrita mais recente, cada lançamento
//! com as pernas na ordem gravada. Uma perna conta em `coalesce(dat_installment_due, dat_posted_on)`; o valor gravado traz
//! o sentido no sinal. As contas vêm do plano, numa leitura só.

use super::{amount, infrastructure};
use crate::domain::{ImportLedgerRepository, IngestResult, PastLeg, PastTransaction};
use br_commons::business::BusinessError;
use br_commons::chrono::Date;
use br_commons::persistence::sql::{DataSource, Row, SqlResult, Value};
use dracma_accounting::domain::{Account, AccountRepository};
use std::collections::HashMap;
use std::sync::Arc;

const SELECT: &str = "select t.id_transaction, t.dat_posted_on, cast(t.num_installment_total as bigint) as num_installments, \
     t.txt_name, t.txt_description, s.id_split, s.cod_account, s.dec_amount, \
     cast(s.num_installment as bigint) as num_installment, \
     coalesce(s.dat_installment_due, t.dat_posted_on) as dat_effective, \
     cast(s.flg_reversal as bigint) as flg_reversal, s.txt_memo \
     from transaction t join transaction_split s on s.cod_transaction = t.id_transaction";
const ORDER: &str =
    " order by t.dat_posted_on desc, t.tms_created_at desc, t.id_transaction, s.num_split";

/// Os lançamentos no PostgreSQL, como a importação os lê.
#[derive(Clone)]
pub struct SqlImportLedgerRepository {
    database: DataSource,
    accounts: Arc<dyn AccountRepository>,
}

struct Loose {
    transaction: String,
    date: Date,
    installments: i64,
    name: Option<String>,
    description: Option<String>,
    split: String,
    account: String,
    amount: br_commons::money::MonetaryAmount,
    installment: Option<i64>,
    effective: Date,
    reversal: i64,
    memo: Option<String>,
}

fn map(row: &Row) -> SqlResult<Loose> {
    Ok(Loose {
        transaction: row.get("id_transaction")?,
        date: row.get("dat_posted_on")?,
        installments: row.get("num_installments")?,
        name: row.get("txt_name")?,
        description: row.get("txt_description")?,
        split: row.get("id_split")?,
        account: row.get("cod_account")?,
        amount: amount(row, "dec_amount")?,
        installment: row.get("num_installment")?,
        effective: row.get("dat_effective")?,
        reversal: row.get("flg_reversal")?,
        memo: row.get("txt_memo")?,
    })
}

impl SqlImportLedgerRepository {
    /// Sobre `database`, com as contas de `accounts`.
    pub fn new(database: DataSource, accounts: Arc<dyn AccountRepository>) -> Self {
        Self { database, accounts }
    }

    fn select(&self, sql: &str, params: &[Value]) -> IngestResult<Vec<PastTransaction>> {
        let rows = self.database.query(sql, params).map_err(infrastructure)?;
        let loose = rows
            .iter()
            .map(map)
            .collect::<SqlResult<Vec<_>>>()
            .map_err(infrastructure)?;
        let chart: HashMap<String, Account> = self
            .accounts
            .chart()?
            .into_iter()
            .map(|account| (account.id.clone(), account))
            .collect();
        let mut transactions: Vec<PastTransaction> = Vec::new();
        for row in loose {
            let account = chart.get(&row.account).cloned().ok_or_else(|| {
                BusinessError::Infrastructure(format!("account {} of a leg is gone", row.account))
            })?;
            let memo = row
                .memo
                .map(|memo| memo.trim().to_owned())
                .filter(|memo| !memo.is_empty());
            let leg = PastLeg {
                id: row.split,
                account,
                incoming: !row.amount.is_negative(),
                amount: row.amount.abs(),
                installment: row.installment,
                effective: row.effective,
                reversal: row.reversal != 0,
                refund: row.reversal == 2,
                memo,
            };
            match transactions.last_mut() {
                Some(last) if last.id == row.transaction => last.legs.push(leg),
                _ => transactions.push(PastTransaction {
                    id: row.transaction,
                    date: row.date,
                    name: row.name.unwrap_or_default(),
                    description: row.description,
                    installments: row.installments,
                    legs: vec![leg],
                }),
            }
        }
        Ok(transactions)
    }
}

impl ImportLedgerRepository for SqlImportLedgerRepository {
    fn all(&self) -> IngestResult<Vec<PastTransaction>> {
        self.select(&format!("{SELECT}{ORDER}"), &[])
    }

    fn touching(
        &self,
        account: &Account,
        first: Date,
        last: Date,
    ) -> IngestResult<Vec<PastTransaction>> {
        self.select(
            &format!(
                "{SELECT} where t.id_transaction in (select cod_transaction from transaction_split where cod_account = $1) \
                 and coalesce(s.dat_installment_due, t.dat_posted_on) between $2 and $3{ORDER}"
            ),
            &[account.id.as_str().into(), first.into(), last.into()],
        )
    }
}
