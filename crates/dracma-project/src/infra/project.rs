//! Tabela `project`: uma linha por projeto, todo projeto gravado e listado do livro [`LEDGER_ID`]. Uma perna está num
//! projeto quando está num item dele (`transaction_split.cod_item`); remover o projeto remove os itens pelas chaves
//! estrangeiras, e as pernas neles saem dele (`on delete set null`). Toda escrita roda na transação de quem chama.

use super::item::placeholders;
use super::{infrastructure, now};
use crate::domain::{Project, ProjectRepository, ProjectResult};
use br_commons::persistence::sql::{DataSource, Row, SqlResult, Value};
use dracma_accounting::domain::LEDGER_ID;
use std::collections::HashMap;

/// Os projetos no PostgreSQL.
#[derive(Clone)]
pub struct SqlProjectRepository {
    database: DataSource,
}

impl SqlProjectRepository {
    /// Sobre `database`.
    pub fn new(database: DataSource) -> Self {
        Self { database }
    }

    fn select(&self, sql: &str, params: &[Value]) -> ProjectResult<Vec<Project>> {
        let rows = self.database.query(sql, params).map_err(infrastructure)?;
        rows.iter()
            .map(map)
            .collect::<SqlResult<_>>()
            .map_err(infrastructure)
    }
}

fn map(row: &Row) -> SqlResult<Project> {
    Ok(Project::new(
        row.get::<String>("id_project")?,
        row.get::<String>("txt_name")?,
    ))
}

impl ProjectRepository for SqlProjectRepository {
    fn list(&self) -> ProjectResult<Vec<Project>> {
        self.select(
            "select id_project, txt_name from project where cod_ledger = $1 order by txt_name",
            &[LEDGER_ID.into()],
        )
    }

    fn find(&self, id: &str) -> ProjectResult<Option<Project>> {
        Ok(self
            .select(
                "select id_project, txt_name from project where id_project = $1",
                &[id.into()],
            )?
            .pop())
    }

    fn insert(&self, project: &Project) -> ProjectResult<Project> {
        self.database
            .execute(
                "insert into project (cod_ledger, id_project, txt_name, tms_created_at, tms_updated_at) \
                 values ($1, $2, $3, $4, $4)",
                &[
                    LEDGER_ID.into(),
                    project.id.as_str().into(),
                    project.name.as_str().into(),
                    now(),
                ],
            )
            .map_err(infrastructure)?;
        Ok(project.clone())
    }

    fn update(&self, project: &Project) -> ProjectResult<Project> {
        self.database
            .execute(
                "update project set txt_name = $2, tms_updated_at = $3 where id_project = $1",
                &[
                    project.id.as_str().into(),
                    project.name.as_str().into(),
                    now(),
                ],
            )
            .map_err(infrastructure)?;
        Ok(project.clone())
    }

    fn delete(&self, project: &Project) -> ProjectResult<()> {
        self.database
            .execute(
                "delete from project where id_project = $1",
                &[project.id.as_str().into()],
            )
            .map_err(infrastructure)
            .map(drop)
    }

    fn transactions(&self, project: &Project) -> ProjectResult<i64> {
        let rows = self
            .database
            .query(
                "select count(distinct s.cod_transaction) from transaction_split s \
                 join project_item item on item.id_item = s.cod_item where item.cod_project = $1",
                &[project.id.as_str().into()],
            )
            .map_err(infrastructure)?;
        rows[0].get_at(0).map_err(infrastructure)
    }

    fn of(&self, transactions: &[&str]) -> ProjectResult<HashMap<String, Project>> {
        if transactions.is_empty() {
            return Ok(HashMap::new());
        }
        let params: Vec<Value> = transactions.iter().map(|id| (*id).into()).collect();
        let rows = self
            .database
            .query(
                &format!(
                    "select s.cod_transaction, p.id_project, p.txt_name from transaction_split s \
                     join project_item item on item.id_item = s.cod_item \
                     join project p on p.id_project = item.cod_project \
                     where s.cod_transaction in ({}) order by s.cod_transaction, s.num_split",
                    placeholders(1, transactions.len())
                ),
                &params,
            )
            .map_err(infrastructure)?;
        let mut owners = HashMap::new();
        for row in &rows {
            let transaction: String = row.get("cod_transaction").map_err(infrastructure)?;
            if let std::collections::hash_map::Entry::Vacant(owner) = owners.entry(transaction) {
                owner.insert(map(row).map_err(infrastructure)?);
            }
        }
        Ok(owners)
    }
}
