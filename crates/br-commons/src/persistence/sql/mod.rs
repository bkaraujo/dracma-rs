//! `br.commons.persistence.jdbc` sem JDBC: driver PostgreSQL próprio (protocolo v3, SCRAM-SHA-256), pool, transações,
//! migrações e repositório por tabela.

pub mod connection;
pub mod datasource;
pub mod error;
pub mod migration;
pub mod pool;
mod protocol;
pub mod repository;
pub mod scram;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
pub mod value;

pub use connection::{Config, Connection, TxStatus};
pub use datasource::{DataSource, TransactionInitializer};
pub use error::{SqlError, SqlResult};
pub use migration::{Migration, Migrator};
pub use pool::{Pool, PoolConfig, PooledConnection};
pub use repository::{Repository, RowMapper};
pub use value::{Column, FromValue, Row, Value};
