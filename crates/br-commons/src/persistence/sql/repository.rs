//! Repositório genérico por tabela (`jdbc.JDBCRepository` + `RowMapper`): descobre colunas e chave primária no
//! catálogo do PostgreSQL ao ser criado e gera o CRUD. Quem usa só implementa [`RowMapper`]: linha para entidade e
//! entidade para valores por coluna.
//!
//! Todo SQL gerado usa [`Repository::qualified_table`]. Identificadores não são citados. `save` é um upsert nativo
//! (`INSERT ... ON CONFLICT`), atômico no banco.

use super::datasource::DataSource;
use super::error::{SqlError, SqlResult};
use super::value::{Row, Value};
use crate::locale::{ErrorKey, Value as Arg};
use std::marker::PhantomData;

/// A ponte entre linha e entidade.
pub trait RowMapper<T> {
    /// A entidade da linha atual.
    ///
    /// # Errors
    /// Coluna ausente ou de tipo diferente do esperado.
    fn map(&self, row: &Row) -> SqlResult<T>;

    /// Os valores da entidade por coluna (nome sem diferenciar maiúsculas).
    fn values(&self, entity: &T) -> Vec<(String, Value)>;

    /// Colunas preservadas no `UPDATE` (ex.: data de criação); vazio por padrão.
    fn update_immutable_columns(&self) -> Vec<String> {
        Vec::new()
    }
}

/// CRUD de uma tabela.
pub struct Repository<T, M: RowMapper<T>> {
    datasource: DataSource,
    mapper: M,
    schema: Option<String>,
    table: String,
    columns: Vec<String>,
    primary_keys: Vec<String>,
    entity: PhantomData<fn() -> T>,
}

impl<T, M: RowMapper<T>> Repository<T, M> {
    /// Cria o repositório de `schema.table` consultando o catálogo.
    ///
    /// # Errors
    /// Falha ao consultar ou tabela sem colunas (inexistente).
    pub fn new(
        datasource: &DataSource,
        mapper: M,
        schema: Option<&str>,
        table: &str,
    ) -> SqlResult<Self> {
        let schema = schema.filter(|name| !name.trim().is_empty());
        let schema_arg: Value = schema.map(str::to_owned).into();
        let columns = datasource
            .query(
                "select column_name from information_schema.columns \
                 where table_schema = coalesce($1, current_schema()) and lower(table_name) = lower($2) \
                 order by ordinal_position",
                &[schema_arg.clone(), table.into()],
            )?
            .iter()
            .map(|row| row.get_at::<String>(0))
            .collect::<SqlResult<Vec<_>>>()?;
        if columns.is_empty() {
            return Err(SqlError::new(format!(
                "table {table} has no columns (not found)"
            )));
        }
        let primary_keys = datasource
            .query(
                "select k.column_name from information_schema.table_constraints c \
                 join information_schema.key_column_usage k \
                   on k.constraint_name = c.constraint_name and k.constraint_schema = c.constraint_schema \
                  and k.table_name = c.table_name \
                 where c.constraint_type = 'PRIMARY KEY' \
                   and c.table_schema = coalesce($1, current_schema()) and lower(c.table_name) = lower($2) \
                 order by k.ordinal_position",
                &[schema_arg, table.into()],
            )?
            .iter()
            .map(|row| row.get_at::<String>(0))
            .collect::<SqlResult<Vec<_>>>()?;
        Ok(Self {
            datasource: datasource.clone(),
            mapper,
            schema: schema.map(str::to_owned),
            table: table.to_owned(),
            columns,
            primary_keys,
            entity: PhantomData,
        })
    }

    /// `schema.table`, ou `table` sem esquema: o nome que todo SQL gerado usa.
    pub fn qualified_table(&self) -> String {
        match &self.schema {
            Some(schema) => format!("{schema}.{}", self.table),
            None => self.table.clone(),
        }
    }

    /// As colunas, na ordem da tabela.
    pub fn columns(&self) -> &[String] {
        &self.columns
    }

    /// As colunas da chave primária, na ordem da chave.
    pub fn primary_keys(&self) -> &[String] {
        &self.primary_keys
    }

    /// Todas as linhas, sem paginação.
    ///
    /// # Errors
    /// Falha de SQL ou de mapeamento.
    pub fn find_all(&self) -> SqlResult<Vec<T>> {
        let sql = format!(
            "select {} from {}",
            self.column_list(),
            self.qualified_table()
        );
        self.datasource
            .query(&sql, &[])?
            .iter()
            .map(|row| self.mapper.map(row))
            .collect()
    }

    /// A entidade de chave `pk` (valores na ordem de [`Repository::primary_keys`]).
    ///
    /// # Errors
    /// Falha de SQL ou de mapeamento.
    pub fn find_by_id(&self, pk: &[Value]) -> SqlResult<Option<T>> {
        let sql = format!(
            "select {} from {} where {}",
            self.column_list(),
            self.qualified_table(),
            self.pk_where(1)
        );
        self.datasource
            .query(&sql, pk)?
            .first()
            .map(|row| self.mapper.map(row))
            .transpose()
    }

    /// Se existe a chave `pk`.
    ///
    /// # Errors
    /// Falha de SQL.
    pub fn exists(&self, pk: &[Value]) -> SqlResult<bool> {
        let sql = format!(
            "select 1 from {} where {}",
            self.qualified_table(),
            self.pk_where(1)
        );
        Ok(!self.datasource.query(&sql, pk)?.is_empty())
    }

    /// Quantas linhas.
    ///
    /// # Errors
    /// Falha de SQL.
    pub fn count(&self) -> SqlResult<i64> {
        let sql = format!("select count(*) from {}", self.qualified_table());
        self.datasource
            .query(&sql, &[])?
            .first()
            .ok_or_else(|| SqlError::new("count returned no row"))?
            .get_at(0)
    }

    /// `INSERT` da entidade.
    ///
    /// # Errors
    /// Falha de SQL (ex.: chave repetida).
    pub fn insert(&self, entity: T) -> SqlResult<T> {
        let values = self.mapper.values(&entity);
        let placeholders = self.placeholders();
        let sql = format!(
            "insert into {} ({}) values ({placeholders})",
            self.qualified_table(),
            self.column_list()
        );
        self.datasource
            .execute(&sql, &self.ordered(&self.columns, &values))?;
        Ok(entity)
    }

    /// `UPDATE` da entidade pela chave, sem tocar nas colunas imutáveis.
    ///
    /// # Errors
    /// Falha de SQL.
    pub fn update(&self, entity: T) -> SqlResult<T> {
        let values = self.mapper.values(&entity);
        let updatable = self.updatable_columns();
        let set = updatable
            .iter()
            .enumerate()
            .map(|(index, column)| format!("{column} = ${}", index + 1))
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "update {} set {set} where {}",
            self.qualified_table(),
            self.pk_where(updatable.len() + 1)
        );
        let mut params = self.ordered(&updatable, &values);
        params.extend(self.ordered(&self.primary_keys, &values));
        self.datasource.execute(&sql, &params)?;
        Ok(entity)
    }

    /// Insere ou atualiza: `INSERT ... ON CONFLICT (pk) DO UPDATE`, atômico no banco. Sem chave primária, só insere.
    ///
    /// # Errors
    /// Falha de SQL ([`ErrorKey::SaveFailed`]).
    pub fn save(&self, entity: T) -> SqlResult<T> {
        if self.primary_keys.is_empty() {
            return self.insert(entity);
        }
        let values = self.mapper.values(&entity);
        let updatable = self.updatable_columns();
        let action = if updatable.is_empty() {
            "do nothing".to_owned()
        } else {
            format!(
                "do update set {}",
                updatable
                    .iter()
                    .map(|column| format!("{column} = excluded.{column}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        let sql = format!(
            "insert into {} ({}) values ({}) on conflict ({}) {action}",
            self.qualified_table(),
            self.column_list(),
            self.placeholders(),
            self.primary_keys.join(", ")
        );
        self.datasource
            .execute(&sql, &self.ordered(&self.columns, &values))
            .map_err(|error| {
                SqlError::localized(
                    ErrorKey::SaveFailed,
                    &[
                        Arg::Str(self.qualified_table()),
                        Arg::Str(error.message().to_owned()),
                    ],
                )
            })?;
        Ok(entity)
    }

    /// Remove a chave `pk`.
    ///
    /// # Errors
    /// Falha de SQL.
    pub fn delete_by_id(&self, pk: &[Value]) -> SqlResult<()> {
        let sql = format!(
            "delete from {} where {}",
            self.qualified_table(),
            self.pk_where(1)
        );
        self.datasource.execute(&sql, pk).map(drop)
    }

    fn column_list(&self) -> String {
        self.columns.join(", ")
    }

    fn placeholders(&self) -> String {
        (1..=self.columns.len())
            .map(|index| format!("${index}"))
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn pk_where(&self, first: usize) -> String {
        self.primary_keys
            .iter()
            .enumerate()
            .map(|(index, column)| format!("{column} = ${}", first + index))
            .collect::<Vec<_>>()
            .join(" and ")
    }

    fn updatable_columns(&self) -> Vec<String> {
        let immutable = self.mapper.update_immutable_columns();
        let listed = |list: &[String], column: &str| {
            list.iter().any(|item| item.eq_ignore_ascii_case(column))
        };
        self.columns
            .iter()
            .filter(|column| !listed(&self.primary_keys, column) && !listed(&immutable, column))
            .cloned()
            .collect()
    }

    fn ordered(&self, columns: &[String], values: &[(String, Value)]) -> Vec<Value> {
        columns
            .iter()
            .map(|column| {
                values
                    .iter()
                    .find(|(name, _)| name.eq_ignore_ascii_case(column))
                    .map_or(Value::Null, |(_, value)| value.clone())
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::sql::testing::{database_or_skip, datasource, new_database};
    use std::thread;

    #[derive(Debug, Clone, PartialEq)]
    struct Item {
        id: i64,
        name: String,
        created: String,
    }

    struct ItemMapper;

    impl RowMapper<Item> for ItemMapper {
        fn map(&self, row: &Row) -> SqlResult<Item> {
            Ok(Item {
                id: row.get("ID")?,
                name: row.get("NAME")?,
                created: row.get("CREATED")?,
            })
        }

        fn values(&self, item: &Item) -> Vec<(String, Value)> {
            vec![
                ("ID".into(), item.id.into()),
                ("NAME".into(), item.name.as_str().into()),
                ("CREATED".into(), item.created.as_str().into()),
            ]
        }

        fn update_immutable_columns(&self) -> Vec<String> {
            vec!["CREATED".into()]
        }
    }

    fn item(id: i64, name: &str, created: &str) -> Item {
        Item {
            id,
            name: name.into(),
            created: created.into(),
        }
    }

    fn repository() -> Option<Repository<Item, ItemMapper>> {
        let config = new_database()?;
        let ds = datasource(&config, 1, 10);
        ds.execute("create schema sales", &[]).unwrap();
        let ddl = "(id bigint primary key, name varchar(50), created varchar(20))";
        ds.execute(&format!("create table sales.item {ddl}"), &[])
            .unwrap();
        // Mesmo nome no esquema padrão: SQL sem qualificação cairia nesta.
        ds.execute(&format!("create table item {ddl}"), &[])
            .unwrap();
        ds.execute("insert into item values (99, 'wrong schema', 'x')", &[])
            .unwrap();
        Some(Repository::new(&ds, ItemMapper, Some("sales"), "item").unwrap())
    }

    #[test]
    fn generated_sql_uses_the_schema() {
        let Some(repository) = repository() else {
            return;
        };
        assert_eq!(repository.qualified_table(), "sales.item");
        assert_eq!(repository.columns(), ["id", "name", "created"]);
        assert_eq!(repository.primary_keys(), ["id"]);
        assert_eq!(repository.count().unwrap(), 0);
        assert_eq!(repository.find_by_id(&[99.into()]).unwrap(), None);

        repository.insert(item(1, "pen", "monday")).unwrap();
        assert_eq!(repository.find_all().unwrap(), [item(1, "pen", "monday")]);
        assert!(repository.exists(&[1.into()]).unwrap());
        repository.update(item(1, "pencil", "tuesday")).unwrap();
        assert_eq!(
            repository.find_by_id(&[1.into()]).unwrap(),
            Some(item(1, "pencil", "monday"))
        );
        repository.delete_by_id(&[1.into()]).unwrap();
        assert_eq!(repository.count().unwrap(), 0);
        assert!(repository.insert(item(2, "a", "b")).is_ok());
        assert!(repository.insert(item(2, "a", "b")).is_err());
    }

    #[test]
    fn save_is_an_upsert_that_keeps_immutable_columns() {
        let Some(repository) = repository() else {
            return;
        };
        repository.save(item(1, "pen", "monday")).unwrap();
        repository.save(item(1, "pencil", "tuesday")).unwrap();
        assert_eq!(
            repository.find_all().unwrap(),
            [item(1, "pencil", "monday")]
        );
    }

    #[test]
    fn concurrent_saves_of_the_same_key_do_not_collide() {
        let Some(repository) = repository() else {
            return;
        };
        thread::scope(|scope| {
            let handles: Vec<_> = (0..8)
                .map(|writer| {
                    let repository = &repository;
                    scope.spawn(move || {
                        for _ in 0..20 {
                            repository
                                .save(item(7, &format!("writer{writer}"), "first"))
                                .unwrap();
                        }
                    })
                })
                .collect();
            for handle in handles {
                handle.join().unwrap();
            }
        });
        assert_eq!(repository.count().unwrap(), 1);
    }

    #[test]
    fn unknown_table_is_refused() {
        let config = database_or_skip!();
        let ds = datasource(&config, 1, 2);
        assert!(Repository::new(&ds, ItemMapper, None, "missing").is_err());
    }
}
