//! Tabela `project_item`, uma linha por item, e a coluna `cod_item` de `transaction_split`, que aqui só se limpa
//! ([`ProjectItemRepository::unlink`]): ligar uma perna a um item é da gravação do lançamento. Remover o projeto ou a
//! conta remove o item pelas chaves estrangeiras, e as pernas nele saem do projeto (`on delete set null`). O projeto
//! vem na mesma leitura; as contas, do repositório de contas, numa leitura só. Toda escrita roda na transação de quem
//! chama.

use super::{amount, decimal, infrastructure, now};
use crate::domain::{Project, ProjectItem, ProjectItemRepository, ProjectResult};
use br_commons::business::BusinessError;
use br_commons::money::MonetaryAmount;
use br_commons::persistence::sql::{DataSource, Row, SqlResult, Value};
use dracma_accounting::domain::AccountRepository;
use std::collections::HashMap;
use std::sync::Arc;

const SELECT: &str = "select i.id_item, i.cod_project, p.txt_name, i.cod_account, i.txt_description, i.dec_amount \
                      from project_item i join project p on p.id_project = i.cod_project";

/// Os itens dos projetos no PostgreSQL.
#[derive(Clone)]
pub struct SqlProjectItemRepository {
    database: DataSource,
    accounts: Arc<dyn AccountRepository>,
}

/// Uma linha lida, com o id da conta ainda por ler.
struct Loose {
    id: String,
    project: Project,
    account: String,
    description: String,
    expected: MonetaryAmount,
}

fn map(row: &Row) -> SqlResult<Loose> {
    Ok(Loose {
        id: row.get("id_item")?,
        project: Project::new(
            row.get::<String>("cod_project")?,
            row.get::<String>("txt_name")?,
        ),
        account: row.get("cod_account")?,
        description: row.get("txt_description")?,
        expected: amount(row, "dec_amount")?,
    })
}

impl SqlProjectItemRepository {
    /// Sobre `database`, com as contas de `accounts`.
    pub fn new(database: DataSource, accounts: Arc<dyn AccountRepository>) -> Self {
        Self { database, accounts }
    }

    fn select(&self, sql: &str, params: &[Value]) -> ProjectResult<Vec<ProjectItem>> {
        let rows = self.database.query(sql, params).map_err(infrastructure)?;
        let loose = rows
            .iter()
            .map(map)
            .collect::<SqlResult<Vec<_>>>()
            .map_err(infrastructure)?;
        let mut ids: Vec<&str> = loose.iter().map(|item| item.account.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        let accounts = if ids.is_empty() {
            HashMap::new()
        } else {
            self.accounts.find_all(&ids)?
        };
        loose
            .into_iter()
            .map(|item| {
                // a chave estrangeira mantém a conta de todo item
                let account = accounts.get(&item.account).cloned().ok_or_else(|| {
                    BusinessError::Infrastructure(format!(
                        "account {} of an item is gone",
                        item.account
                    ))
                })?;
                Ok(ProjectItem {
                    id: item.id,
                    project: item.project,
                    account,
                    description: item.description,
                    expected: item.expected,
                })
            })
            .collect()
    }
}

impl ProjectItemRepository for SqlProjectItemRepository {
    fn list(&self, project: &Project) -> ProjectResult<Vec<ProjectItem>> {
        self.select(
            &format!("{SELECT} where i.cod_project = $1 order by i.tms_created_at, i.id_item"),
            &[project.id.as_str().into()],
        )
    }

    fn expected(&self) -> ProjectResult<HashMap<String, MonetaryAmount>> {
        let rows = self
            .database
            .query(
                "select cod_project, sum(dec_amount) as dec_amount from project_item group by cod_project",
                &[],
            )
            .map_err(infrastructure)?;
        rows.iter()
            .map(|row| {
                Ok((
                    row.get::<String>("cod_project")?,
                    amount(row, "dec_amount")?,
                ))
            })
            .collect::<SqlResult<_>>()
            .map_err(infrastructure)
    }

    fn find(&self, id: &str) -> ProjectResult<Option<ProjectItem>> {
        Ok(self
            .select(&format!("{SELECT} where i.id_item = $1"), &[id.into()])?
            .pop())
    }

    fn insert(&self, item: &ProjectItem) -> ProjectResult<ProjectItem> {
        self.database
            .execute(
                "insert into project_item (id_item, cod_project, cod_account, txt_description, dec_amount, \
                 tms_created_at, tms_updated_at) values ($1, $2, $3, $4, cast($5 as numeric), $6, $6)",
                &[
                    item.id.as_str().into(),
                    item.project.id.as_str().into(),
                    item.account.id.as_str().into(),
                    item.description.as_str().into(),
                    decimal(item.expected),
                    now(),
                ],
            )
            .map_err(infrastructure)?;
        Ok(item.clone())
    }

    fn update(&self, item: &ProjectItem) -> ProjectResult<ProjectItem> {
        self.database
            .execute(
                "update project_item set cod_account = $2, txt_description = $3, dec_amount = cast($4 as numeric), \
                 tms_updated_at = $5 where id_item = $1",
                &[
                    item.id.as_str().into(),
                    item.account.id.as_str().into(),
                    item.description.as_str().into(),
                    decimal(item.expected),
                    now(),
                ],
            )
            .map_err(infrastructure)?;
        Ok(item.clone())
    }

    fn delete(&self, item: &ProjectItem) -> ProjectResult<()> {
        self.database
            .execute(
                "delete from project_item where id_item = $1",
                &[item.id.as_str().into()],
            )
            .map_err(infrastructure)
            .map(drop)
    }

    /// As pernas do lançamento no item ficam, fora dele.
    fn unlink(&self, item: &ProjectItem, transaction: &str) -> ProjectResult<()> {
        self.database
            .execute(
                "update transaction_split set cod_item = null where cod_transaction = $1 and cod_item = $2",
                &[transaction.into(), item.id.as_str().into()],
            )
            .map_err(infrastructure)
            .map(drop)
    }

    fn find_all(&self, ids: &[&str]) -> ProjectResult<HashMap<String, ProjectItem>> {
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let params: Vec<Value> = ids.iter().map(|id| (*id).into()).collect();
        Ok(self
            .select(
                &format!(
                    "{SELECT} where i.id_item in ({})",
                    placeholders(1, ids.len())
                ),
                &params,
            )?
            .into_iter()
            .map(|item| (item.id.clone(), item))
            .collect())
    }

    fn on(&self, transaction: &str) -> ProjectResult<HashMap<String, ProjectItem>> {
        let rows = self
            .database
            .query(
                "select id_split, cod_item from transaction_split \
                 where cod_transaction = $1 and cod_item is not null",
                &[transaction.into()],
            )
            .map_err(infrastructure)?;
        let legs = rows
            .iter()
            .map(|row| {
                Ok((
                    row.get::<String>("id_split")?,
                    row.get::<String>("cod_item")?,
                ))
            })
            .collect::<SqlResult<Vec<_>>>()
            .map_err(infrastructure)?;
        let mut ids: Vec<&str> = legs.iter().map(|(_, item)| item.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        let items = self.find_all(&ids)?;
        Ok(legs
            .iter()
            .filter_map(|(leg, item)| items.get(item).map(|found| (leg.clone(), found.clone())))
            .collect())
    }

    /// Toda perna fora do seu item antes, depois as pernas de cada item nele: um comando por item, e nenhum repete,
    /// nem por um instante, o item de uma perna da mesma parcela, conta e memo (`uq_transaction_split_installment`).
    fn link(&self, transaction: &str, legs: &HashMap<String, ProjectItem>) -> ProjectResult<()> {
        self.database
            .execute(
                "update transaction_split set cod_item = null where cod_transaction = $1",
                &[transaction.into()],
            )
            .map_err(infrastructure)?;
        let mut by_item: Vec<(&str, Vec<&str>)> = Vec::new();
        let mut sorted: Vec<(&String, &ProjectItem)> = legs.iter().collect();
        sorted.sort_by(|one, other| one.0.cmp(other.0));
        for (leg, item) in sorted {
            match by_item.iter_mut().find(|(id, _)| *id == item.id) {
                Some((_, ids)) => ids.push(leg),
                None => by_item.push((&item.id, vec![leg])),
            }
        }
        for (item, ids) in by_item {
            let mut params: Vec<Value> = vec![item.into(), transaction.into()];
            params.extend(ids.iter().map(|id| Value::from(*id)));
            self.database
                .execute(
                    &format!(
                        "update transaction_split set cod_item = $1 where cod_transaction = $2 and id_split in ({})",
                        placeholders(3, ids.len())
                    ),
                    &params,
                )
                .map_err(infrastructure)?;
        }
        Ok(())
    }
}

/// `count` parâmetros a partir de `$first`: `$3, $4, $5`.
pub(crate) fn placeholders(first: usize, count: usize) -> String {
    (first..first + count)
        .map(|n| format!("${n}"))
        .collect::<Vec<_>>()
        .join(", ")
}
