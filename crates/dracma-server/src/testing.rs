//! Apoio aos testes: banco novo no PostgreSQL em contêiner de `br_commons`, com a V1 e a V2 aplicadas (ou vazio), e o
//! servidor com um `Browser` que fala do loopback. Sem contêiner, o teste é pulado.

use crate::context::Dracma;
use br_commons::persistence::sql::{
    Connection, DataSource, Migrator, PoolConfig, testing::new_database,
};

/// Um banco vazio (sem esquema), ou `None` sem contêiner.
pub(crate) fn empty_database() -> Option<DataSource> {
    let config = new_database()?;
    Some(DataSource::new(config, PoolConfig::new("test", 1, 4)).expect("datasource"))
}

/// Um banco com a V1 e a V2, ou `None` sem contêiner.
pub(crate) fn database() -> Option<DataSource> {
    let config = new_database()?;
    let connect = {
        let config = config.clone();
        move || Connection::connect(&config)
    };
    Migrator::new(connect, crate::schema::known())
        .migrate()
        .expect("migrations");
    Some(DataSource::new(config, PoolConfig::new("test", 1, 4)).expect("datasource"))
}

/// A aplicação sobre um banco migrado.
pub(crate) fn dracma(database: DataSource) -> Dracma {
    crate::l10n::register();
    Dracma::over(database).expect("dracma")
}

macro_rules! database_or_skip {
    () => {
        match $crate::testing::database() {
            Some(database) => database,
            None => return,
        }
    };
}
pub(crate) use database_or_skip;

macro_rules! empty_database_or_skip {
    () => {
        match $crate::testing::empty_database() {
            Some(database) => database,
            None => return,
        }
    };
}
pub(crate) use empty_database_or_skip;
