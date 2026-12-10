//! As somas do que as pernas nos itens de um projeto usaram, lidas de `transaction_split` (`s`, pelo `cod_item`) com o
//! item (`i`), a conta da perna (`a`) e o seu tipo (`k`): só as pernas de contas de despesa (os tipos do relatório de
//! evolução que não são de receita) contam como usado. Nunca escreve: as pernas são dos lançamentos.

use super::{amount, infrastructure};
use crate::domain::{AccountNet, ItemUse, ProjectItemEntry, ProjectResult, ProjectUsageRepository};
use br_commons::persistence::sql::{DataSource, SqlResult};

const SPENT: &str = "k.flg_evolution = 1 and k.flg_revenue = 0";
const REALIZED: &str = "s.flg_realized = 1";
const LEGS: &str = " from transaction_split s join project_item i on i.id_item = s.cod_item \
                    join account a on a.id_account = s.cod_account \
                    join account_type k on k.txt_code = a.txt_type";
const LABEL: &str = "coalesce(t.txt_description, t.txt_name)";

/// As leituras do uso dos projetos no PostgreSQL.
#[derive(Clone)]
pub struct SqlProjectUsageRepository {
    database: DataSource,
}

impl SqlProjectUsageRepository {
    /// Sobre `database`.
    pub fn new(database: DataSource) -> Self {
        Self { database }
    }
}

impl ProjectUsageRepository for SqlProjectUsageRepository {
    fn items(&self, project: &str) -> ProjectResult<Vec<ItemUse>> {
        let sql = format!(
            "select s.cod_item, count(distinct s.cod_transaction) as num_entries, \
             coalesce(sum(case when {REALIZED} and {SPENT} then s.dec_amount else 0 end), 0) as dec_amount_used\
             {LEGS} where i.cod_project = $1 group by s.cod_item"
        );
        let rows = self
            .database
            .query(&sql, &[project.into()])
            .map_err(infrastructure)?;
        rows.iter()
            .map(|row| {
                Ok(ItemUse {
                    item: row.get("cod_item")?,
                    entries: row.get("num_entries")?,
                    used: amount(row, "dec_amount_used")?,
                })
            })
            .collect::<SqlResult<_>>()
            .map_err(infrastructure)
    }

    fn entries(&self, item: &str) -> ProjectResult<Vec<ProjectItemEntry>> {
        let sql = format!(
            "select t.id_transaction, t.dat_posted_on, {LABEL} as txt_label, \
             coalesce(sum(case when {SPENT} then s.dec_amount else 0 end), 0) as dec_amount_used{LEGS} \
             join transaction t on t.id_transaction = s.cod_transaction where s.cod_item = $1 \
             group by t.id_transaction, t.dat_posted_on, t.txt_description, t.txt_name \
             order by t.dat_posted_on, {LABEL}, t.id_transaction"
        );
        let rows = self
            .database
            .query(&sql, &[item.into()])
            .map_err(infrastructure)?;
        rows.iter()
            .map(|row| {
                Ok(ProjectItemEntry {
                    transaction: row.get("id_transaction")?,
                    date: row.get("dat_posted_on")?,
                    description: row.get("txt_label")?,
                    amount: amount(row, "dec_amount_used")?,
                })
            })
            .collect::<SqlResult<_>>()
            .map_err(infrastructure)
    }

    /// A soma por conta das pernas realizadas nos itens do projeto, de qualquer conta (`ReportRepository.project` do
    /// Java, sem o mês: a tela soma todos).
    fn spending(&self, project: &str) -> ProjectResult<Vec<AccountNet>> {
        let rows = self
            .database
            .query(
                "select s.cod_account, sum(s.dec_amount) as dec_net from transaction_split s \
                 where s.flg_realized = 1 \
                 and s.cod_item in (select id_item from project_item where cod_project = $1) \
                 group by s.cod_account",
                &[project.into()],
            )
            .map_err(infrastructure)?;
        rows.iter()
            .map(|row| {
                Ok(AccountNet {
                    account: row.get("cod_account")?,
                    net: amount(row, "dec_net")?,
                })
            })
            .collect::<SqlResult<_>>()
            .map_err(infrastructure)
    }
}
