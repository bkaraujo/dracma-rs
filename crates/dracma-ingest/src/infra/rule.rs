//! Tabela `category_rule`: uma linha por regra, do livro [`LEDGER_ID`], e assim as listadas. Uma alteração reescreve o
//! prefixo e a conta; o livro, os usos e a criação ficam. Remover a conta remove as suas regras (`on delete cascade`). Toda
//! escrita roda na transação de quem chama.

use super::{infrastructure, now};
use crate::domain::{CategoryRule, CategoryRuleRepository, IngestResult};
use br_commons::business::BusinessError;
use br_commons::persistence::sql::{DataSource, Row, SqlResult, Value};
use dracma_accounting::domain::{AccountRepository, LEDGER_ID};
use std::sync::Arc;

const SELECT: &str = "select id_rule, txt_prefix, cod_account, cast(num_uses as bigint) as num_uses from category_rule";

/// As regras de categoria no PostgreSQL.
#[derive(Clone)]
pub struct SqlCategoryRuleRepository {
    database: DataSource,
    accounts: Arc<dyn AccountRepository>,
}

/// Uma linha lida, com o id da conta ainda por ler.
struct Loose {
    id: String,
    prefix: String,
    account: String,
    uses: i64,
}

fn map(row: &Row) -> SqlResult<Loose> {
    Ok(Loose {
        id: row.get("id_rule")?,
        prefix: row.get("txt_prefix")?,
        account: row.get("cod_account")?,
        uses: row.get("num_uses")?,
    })
}

impl SqlCategoryRuleRepository {
    /// Sobre `database`, com as contas de `accounts`.
    pub fn new(database: DataSource, accounts: Arc<dyn AccountRepository>) -> Self {
        Self { database, accounts }
    }

    fn select(&self, sql: &str, params: &[Value]) -> IngestResult<Vec<CategoryRule>> {
        let rows = self.database.query(sql, params).map_err(infrastructure)?;
        let loose = rows
            .iter()
            .map(map)
            .collect::<SqlResult<Vec<_>>>()
            .map_err(infrastructure)?;
        let mut ids: Vec<&str> = loose.iter().map(|rule| rule.account.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        let accounts = self.accounts.find_all(&ids)?;
        loose
            .into_iter()
            .map(|rule| {
                // a chave estrangeira mantém a conta de toda regra
                let category = accounts.get(&rule.account).cloned().ok_or_else(|| {
                    BusinessError::Infrastructure(format!(
                        "account {} of a rule is gone",
                        rule.account
                    ))
                })?;
                Ok(CategoryRule::new(
                    rule.id,
                    &rule.prefix,
                    category,
                    rule.uses,
                ))
            })
            .collect()
    }

    fn execute(&self, sql: &str, params: &[Value]) -> IngestResult<()> {
        self.database
            .execute(sql, params)
            .map_err(infrastructure)
            .map(drop)
    }
}

impl CategoryRuleRepository for SqlCategoryRuleRepository {
    fn list(&self) -> IngestResult<Vec<CategoryRule>> {
        self.select(
            &format!("{SELECT} where cod_ledger = $1 order by upper(txt_prefix)"),
            &[LEDGER_ID.into()],
        )
    }

    fn find(&self, id: &str) -> IngestResult<Option<CategoryRule>> {
        Ok(self
            .select(&format!("{SELECT} where id_rule = $1"), &[id.into()])?
            .pop())
    }

    fn insert(&self, rule: &CategoryRule) -> IngestResult<CategoryRule> {
        self.execute(
            "insert into category_rule (cod_ledger, id_rule, txt_prefix, cod_account, num_uses, tms_created_at, \
             tms_updated_at) values ($1, $2, $3, $4, $5, $6, $6)",
            &[
                LEDGER_ID.into(),
                rule.id.as_str().into(),
                rule.prefix.as_str().into(),
                rule.category.id.as_str().into(),
                Value::Int(rule.uses),
                now(),
            ],
        )?;
        Ok(rule.clone())
    }

    fn update(&self, rule: &CategoryRule) -> IngestResult<CategoryRule> {
        self.execute(
            "update category_rule set txt_prefix = $2, cod_account = $3, tms_updated_at = $4 where id_rule = $1",
            &[
                rule.id.as_str().into(),
                rule.prefix.as_str().into(),
                rule.category.id.as_str().into(),
                now(),
            ],
        )?;
        Ok(rule.clone())
    }

    fn delete(&self, rule: &CategoryRule) -> IngestResult<()> {
        self.execute(
            "delete from category_rule where id_rule = $1",
            &[rule.id.as_str().into()],
        )
    }

    fn used(&self, rule: &CategoryRule) -> IngestResult<()> {
        self.execute(
            "update category_rule set num_uses = num_uses + 1 where id_rule = $1",
            &[rule.id.as_str().into()],
        )
    }
}
