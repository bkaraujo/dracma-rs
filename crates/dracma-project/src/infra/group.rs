//! Tabelas `project_group`, uma linha por grupo do livro [`LEDGER_ID`], e `project_group_member`, uma linha por projeto
//! que está em um grupo, pela chave `cod_project`. Remover um grupo ou um projeto remove, pelas chaves estrangeiras, as
//! suas linhas de membro. Toda escrita roda na transação de quem chama.

use super::{infrastructure, now};
use crate::domain::{Project, ProjectGroup, ProjectGroupRepository, ProjectResult};
use br_commons::persistence::sql::{DataSource, Row, SqlResult, Value};
use dracma_accounting::domain::LEDGER_ID;
use std::collections::HashMap;

/// Os grupos de projetos no PostgreSQL.
#[derive(Clone)]
pub struct SqlProjectGroupRepository {
    database: DataSource,
}

impl SqlProjectGroupRepository {
    /// Sobre `database`.
    pub fn new(database: DataSource) -> Self {
        Self { database }
    }

    fn select(&self, sql: &str, params: &[Value]) -> ProjectResult<Vec<ProjectGroup>> {
        let rows = self.database.query(sql, params).map_err(infrastructure)?;
        rows.iter()
            .map(map)
            .collect::<SqlResult<_>>()
            .map_err(infrastructure)
    }
}

fn map(row: &Row) -> SqlResult<ProjectGroup> {
    Ok(ProjectGroup::new(
        row.get::<String>("id_group")?,
        row.get::<String>("txt_name")?,
    ))
}

impl ProjectGroupRepository for SqlProjectGroupRepository {
    fn list(&self) -> ProjectResult<Vec<ProjectGroup>> {
        self.select(
            "select id_group, txt_name from project_group where cod_ledger = $1 order by txt_name",
            &[LEDGER_ID.into()],
        )
    }

    fn find(&self, id: &str) -> ProjectResult<Option<ProjectGroup>> {
        Ok(self
            .select(
                "select id_group, txt_name from project_group where id_group = $1",
                &[id.into()],
            )?
            .pop())
    }

    fn insert(&self, group: &ProjectGroup) -> ProjectResult<ProjectGroup> {
        self.database
            .execute(
                "insert into project_group (cod_ledger, id_group, txt_name, tms_created_at, tms_updated_at) \
                 values ($1, $2, $3, $4, $4)",
                &[
                    LEDGER_ID.into(),
                    group.id.as_str().into(),
                    group.name.as_str().into(),
                    now(),
                ],
            )
            .map_err(infrastructure)?;
        Ok(group.clone())
    }

    fn update(&self, group: &ProjectGroup) -> ProjectResult<ProjectGroup> {
        self.database
            .execute(
                "update project_group set txt_name = $2, tms_updated_at = $3 where id_group = $1",
                &[group.id.as_str().into(), group.name.as_str().into(), now()],
            )
            .map_err(infrastructure)?;
        Ok(group.clone())
    }

    /// Remove a linha; a chave estrangeira remove os seus membros.
    fn delete(&self, group: &ProjectGroup) -> ProjectResult<()> {
        self.database
            .execute(
                "delete from project_group where id_group = $1",
                &[group.id.as_str().into()],
            )
            .map_err(infrastructure)
            .map(drop)
    }

    fn assign(&self, project: &Project, group: Option<&ProjectGroup>) -> ProjectResult<()> {
        self.database
            .execute(
                "delete from project_group_member where cod_project = $1",
                &[project.id.as_str().into()],
            )
            .map_err(infrastructure)?;
        let Some(group) = group else {
            return Ok(());
        };
        self.database
            .execute(
                "insert into project_group_member (cod_project, cod_group, tms_created_at) values ($1, $2, $3)",
                &[project.id.as_str().into(), group.id.as_str().into(), now()],
            )
            .map_err(infrastructure)
            .map(drop)
    }

    fn memberships(&self) -> ProjectResult<HashMap<String, ProjectGroup>> {
        let rows = self
            .database
            .query(
                "select member.cod_project, owner.id_group, owner.txt_name from project_group_member member \
                 join project_group owner on owner.id_group = member.cod_group where owner.cod_ledger = $1",
                &[LEDGER_ID.into()],
            )
            .map_err(infrastructure)?;
        rows.iter()
            .map(|row| Ok((row.get::<String>("cod_project")?, map(row)?)))
            .collect::<SqlResult<_>>()
            .map_err(infrastructure)
    }
}
