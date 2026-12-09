//! `br.commons.persistence.jdbc` sem JDBC: driver PostgreSQL próprio (protocolo v3, SCRAM-SHA-256), pool, transações,
//! migrações e repositório por tabela.

pub mod connection;
pub mod error;
mod protocol;
pub mod scram;
#[cfg(test)]
pub(crate) mod testing;
pub mod value;

pub use connection::{Config, Connection, TxStatus};
pub use error::{SqlError, SqlResult};
pub use value::{Column, FromValue, Row, Value};
