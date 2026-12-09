//! Pool de conexões (`jdbc.pool.ConnectionPool`): mínimo aberto na criação, crescimento até o máximo, espera limitada
//! quando esgotado, descarte de conexão quebrada, ociosa demais ou velha demais. A manutenção acontece ao pegar e ao
//! devolver (sem thread própria).

use super::connection::{Config, Connection, TxStatus};
use super::error::{SqlError, SqlResult};
use crate::locale::{ErrorKey, Value};
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// Dimensionamento e prazos do pool.
#[derive(Debug, Clone)]
pub struct PoolConfig {
    /// Nome, para mensagens.
    pub name: String,
    /// Conexões abertas na criação e mantidas mesmo ociosas.
    pub min_size: usize,
    /// Máximo de conexões abertas.
    pub max_size: usize,
    /// Quanto esperar por uma conexão livre.
    pub connection_timeout: Duration,
    /// Ociosa há mais que isso é fechada (respeitando `min_size`); `None` não fecha.
    pub idle_timeout: Option<Duration>,
    /// Aberta há mais que isso é reciclada ao ser devolvida ou pega; `None` não recicla.
    pub max_lifetime: Option<Duration>,
    /// Faz `select 1` antes de entregar uma conexão ociosa.
    pub validate: bool,
}

impl PoolConfig {
    /// Pool `name` de `min_size` a `max_size`, com espera de 5 s, sem prazos de ociosidade ou vida e sem validação.
    pub fn new(name: &str, min_size: usize, max_size: usize) -> Self {
        Self {
            name: name.to_owned(),
            min_size,
            max_size: max_size.max(1),
            connection_timeout: Duration::from_secs(5),
            idle_timeout: None,
            max_lifetime: None,
            validate: false,
        }
    }
}

struct Idle {
    connection: Connection,
    since: Instant,
}

#[derive(Default)]
struct State {
    idle: Vec<Idle>,
    total: usize,
    closed: bool,
}

struct Shared {
    database: Config,
    config: PoolConfig,
    state: Mutex<State>,
    available: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn expired(&self, connection: &Connection) -> bool {
        self.config
            .max_lifetime
            .is_some_and(|limit| connection.age() > limit)
    }
}

/// O pool; clonar compartilha o mesmo.
#[derive(Clone)]
pub struct Pool {
    shared: Arc<Shared>,
}

impl Pool {
    /// Abre `min_size` conexões.
    ///
    /// # Errors
    /// Falha ao abrir alguma delas ([`ErrorKey::PoolInitFailed`]).
    pub fn new(database: Config, config: PoolConfig) -> SqlResult<Self> {
        let mut idle = Vec::with_capacity(config.min_size);
        for _ in 0..config.min_size {
            let connection = Connection::connect(&database).map_err(|error| {
                SqlError::localized(
                    ErrorKey::PoolInitFailed,
                    &[Value::Str(error.message().to_owned())],
                )
            })?;
            idle.push(Idle {
                connection,
                since: Instant::now(),
            });
        }
        let total = idle.len();
        Ok(Self {
            shared: Arc::new(Shared {
                database,
                config,
                state: Mutex::new(State {
                    idle,
                    total,
                    closed: false,
                }),
                available: Condvar::new(),
            }),
        })
    }

    /// Pega uma conexão, esperando até `connection_timeout`.
    ///
    /// # Errors
    /// Pool fechado, tempo esgotado ou falha ao abrir uma nova.
    pub fn acquire(&self) -> SqlResult<PooledConnection> {
        let shared = &self.shared;
        let deadline = Instant::now() + shared.config.connection_timeout;
        let mut state = shared.lock();
        loop {
            if state.closed {
                return Err(SqlError::localized(ErrorKey::PoolClosed, &[]));
            }
            if let Some(idle) = state.idle.pop() {
                let stale = shared.expired(&idle.connection)
                    || idle.connection.is_broken()
                    || shared.config.idle_timeout.is_some_and(|limit| {
                        idle.since.elapsed() > limit && state.total > shared.config.min_size
                    });
                if stale {
                    state.total -= 1;
                    continue;
                }
                if shared.config.validate {
                    drop(state);
                    let mut connection = idle.connection;
                    if connection.is_valid() {
                        return Ok(self.lend(connection));
                    }
                    state = shared.lock();
                    state.total -= 1;
                    continue;
                }
                return Ok(self.lend(idle.connection));
            }
            if state.total < shared.config.max_size {
                state.total += 1;
                drop(state);
                return match Connection::connect(&shared.database) {
                    Ok(connection) => Ok(self.lend(connection)),
                    Err(error) => {
                        shared.lock().total -= 1;
                        shared.available.notify_one();
                        Err(error)
                    }
                };
            }
            let now = Instant::now();
            if now >= deadline {
                return Err(SqlError::localized(
                    ErrorKey::PoolTimeout,
                    &[
                        Value::Str(shared.config.connection_timeout.as_millis().to_string()),
                        Value::Str(shared.config.name.clone()),
                    ],
                ));
            }
            state = shared
                .available
                .wait_timeout(state, deadline - now)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }

    fn lend(&self, connection: Connection) -> PooledConnection {
        PooledConnection {
            connection: Some(connection),
            shared: Arc::clone(&self.shared),
        }
    }

    /// Conexões abertas (emprestadas e ociosas).
    pub fn total(&self) -> usize {
        self.shared.lock().total
    }

    /// Conexões ociosas.
    pub fn available(&self) -> usize {
        self.shared.lock().idle.len()
    }

    /// Conexões emprestadas.
    pub fn active(&self) -> usize {
        let state = self.shared.lock();
        state.total - state.idle.len()
    }

    /// Se foi fechado.
    pub fn is_closed(&self) -> bool {
        self.shared.lock().closed
    }

    /// Fecha as conexões ociosas e recusa novas aquisições; as emprestadas fecham ao ser devolvidas.
    pub fn close(&self) {
        let idle = {
            let mut state = self.shared.lock();
            state.closed = true;
            state.total -= state.idle.len();
            std::mem::take(&mut state.idle)
        };
        self.shared.available.notify_all();
        for entry in idle {
            entry.connection.close();
        }
    }
}

/// Uma conexão emprestada; ao sair de escopo volta ao pool (revertida se ficou em transação).
pub struct PooledConnection {
    connection: Option<Connection>,
    shared: Arc<Shared>,
}

impl Deref for PooledConnection {
    type Target = Connection;

    #[allow(clippy::expect_used, reason = "a conexão só sai em Drop")]
    fn deref(&self) -> &Connection {
        self.connection
            .as_ref()
            .expect("connection present until drop")
    }
}

impl DerefMut for PooledConnection {
    #[allow(clippy::expect_used, reason = "a conexão só sai em Drop")]
    fn deref_mut(&mut self) -> &mut Connection {
        self.connection
            .as_mut()
            .expect("connection present until drop")
    }
}

impl Drop for PooledConnection {
    fn drop(&mut self) {
        let Some(mut connection) = self.connection.take() else {
            return;
        };
        if connection.status() != TxStatus::Idle && !connection.is_broken() {
            let _ = connection.rollback();
        }
        let keep = !connection.is_broken()
            && connection.status() == TxStatus::Idle
            && !self.shared.expired(&connection);
        let mut state = self.shared.lock();
        if keep && !state.closed {
            state.idle.push(Idle {
                connection,
                since: Instant::now(),
            });
        } else {
            state.total -= 1;
            drop(state);
            connection.close();
        }
        self.shared.available.notify_one();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::sql::testing::database_or_skip;
    use std::sync::Barrier;
    use std::thread;

    #[test]
    fn grows_to_meet_concurrent_demand() {
        let config = database_or_skip!();
        let pool = Pool::new(config, PoolConfig::new("grow", 1, 4)).unwrap();
        assert_eq!((pool.total(), pool.available()), (1, 1));
        let barrier = Barrier::new(4);
        thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    let mut connection = pool.acquire().unwrap();
                    connection.simple("select 1").unwrap();
                    barrier.wait(); // as quatro conexões existem ao mesmo tempo
                    assert_eq!(pool.active(), 4);
                    barrier.wait(); // ninguém devolve antes de todos conferirem
                });
            }
        });
        assert_eq!((pool.total(), pool.active(), pool.available()), (4, 0, 4));
    }

    #[test]
    fn sustained_burst_keeps_the_accounting_consistent() {
        let config = database_or_skip!();
        let pool = Pool::new(config, PoolConfig::new("burst", 2, 3)).unwrap();
        thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    for _ in 0..25 {
                        let mut connection = pool.acquire().unwrap();
                        connection.simple("select 1").unwrap();
                        assert!(pool.total() <= 3);
                    }
                });
            }
        });
        assert_eq!(pool.active(), 0);
        assert_eq!(pool.total(), pool.available());
        assert!((2..=3).contains(&pool.total()));
    }

    #[test]
    fn exhaustion_times_out_and_close_refuses_new_borrows() {
        let config = database_or_skip!();
        let mut settings = PoolConfig::new("tiny", 0, 1);
        settings.connection_timeout = Duration::from_millis(200);
        let pool = Pool::new(config, settings).unwrap();
        let held = pool.acquire().unwrap();
        let started = Instant::now();
        let error = pool.acquire().err().unwrap();
        assert!(started.elapsed() >= Duration::from_millis(200));
        assert!(error.message().contains("tiny"), "{error}");
        drop(held);
        assert!(pool.acquire().is_ok());
        pool.close();
        assert!(pool.is_closed());
        assert!(pool.acquire().is_err());
        assert_eq!(pool.total(), 0);
    }

    #[test]
    fn a_connection_left_in_a_transaction_is_rolled_back_on_return() {
        let config = database_or_skip!();
        let pool = Pool::new(config, PoolConfig::new("dirty", 0, 1)).unwrap();
        {
            let mut connection = pool.acquire().unwrap();
            connection.simple("create table t (id int)").unwrap();
            connection.begin().unwrap();
            connection.simple("insert into t values (1)").unwrap();
        }
        let mut connection = pool.acquire().unwrap();
        assert_eq!(connection.status(), TxStatus::Idle);
        assert!(connection.simple("select * from t").unwrap().is_empty());
    }
}
