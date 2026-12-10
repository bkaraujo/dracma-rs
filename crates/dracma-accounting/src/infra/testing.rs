//! Banco de teste: um banco novo no PostgreSQL em contêiner de `br_commons`, com a V1 e a V2 da aplicação (cópias das
//! do Java, em `db/migration`). Sem contêiner, `None`: o teste é pulado.

use br_commons::persistence::sql::{
    Connection, DataSource, Migration, Migrator, PoolConfig, testing::new_database,
};

const V1: &str = include_str!("../../../../db/migration/V1__account.sql");
const V2: &str = include_str!("../../../../db/migration/V2__category_rule.sql");

/// Um banco migrado e vazio de lançamentos, ou `None` sem contêiner.
pub(crate) fn database() -> Option<DataSource> {
    let config = new_database()?;
    let connect = {
        let config = config.clone();
        move || Connection::connect(&config)
    };
    let migrations = vec![
        Migration::new(1, "account", V1),
        Migration::new(2, "category rule", V2),
    ];
    Migrator::new(connect, migrations)
        .migrate()
        .expect("migrations");
    Some(DataSource::new(config, PoolConfig::new("test", 1, 4)).expect("datasource"))
}

/// Devolve o banco de teste, ou sai do teste (pulado) quando não há contêiner.
macro_rules! database_or_skip {
    () => {
        match $crate::infra::testing::database() {
            Some(database) => database,
            None => return,
        }
    };
}
pub(crate) use database_or_skip;
