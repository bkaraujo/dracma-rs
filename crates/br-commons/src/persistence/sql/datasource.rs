//! `DataSource`: pool mais transação por thread (`jdbc.DataSource`, `Transactions`). Quem chama `in_transaction` aninhado
//! na mesma thread participa da transação aberta (propagação REQUIRED); só o nível externo comita. `Err` ou pânico no
//! trabalho reverte; `after_commit` roda depois do commit externo.

use super::connection::Connection;
use super::error::{SqlError, SqlResult};
use super::pool::{Pool, PoolConfig, PooledConnection};
use super::value::{Row, Value};
use crate::locale::{ErrorKey, Value as Arg};
use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// Roda no início da transação externa, antes do trabalho (ex.: `set_config('app.tenant', $1, true)` para RLS).
pub type TransactionInitializer = dyn Fn(&mut Connection) -> SqlResult<()> + Send + Sync;

type Hook = Box<dyn FnOnce() + Send>;

struct Active {
    datasource: u64,
    connection: PooledConnection,
    depth: usize,
    rollback_only: bool,
    hooks: Vec<Hook>,
}

thread_local! {
    static ACTIVE: RefCell<Vec<Active>> = const { RefCell::new(Vec::new()) };
}

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

struct Inner {
    id: u64,
    pool: Pool,
    initializer: Option<Arc<TransactionInitializer>>,
}

/// Fonte de conexões e de transações; clonar compartilha o mesmo pool.
#[derive(Clone)]
pub struct DataSource {
    inner: Arc<Inner>,
}

impl DataSource {
    /// Abre o pool.
    ///
    /// # Errors
    /// Falha ao abrir as conexões mínimas.
    pub fn new(database: super::Config, pool: PoolConfig) -> SqlResult<Self> {
        Self::build(database, pool, None)
    }

    /// Como [`DataSource::new`], com `initializer` no início de cada transação externa.
    ///
    /// # Errors
    /// Falha ao abrir as conexões mínimas.
    pub fn with_initializer(
        database: super::Config,
        pool: PoolConfig,
        initializer: impl Fn(&mut Connection) -> SqlResult<()> + Send + Sync + 'static,
    ) -> SqlResult<Self> {
        Self::build(database, pool, Some(Arc::new(initializer)))
    }

    fn build(
        database: super::Config,
        pool: PoolConfig,
        initializer: Option<Arc<TransactionInitializer>>,
    ) -> SqlResult<Self> {
        Ok(Self {
            inner: Arc::new(Inner {
                id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
                pool: Pool::new(database, pool)?,
                initializer,
            }),
        })
    }

    /// O pool (contadores e fechamento).
    pub fn pool(&self) -> &Pool {
        &self.inner.pool
    }

    /// Fecha o pool.
    pub fn close(&self) {
        self.inner.pool.close();
    }

    /// Consulta; participa da transação da thread, se houver, senão usa uma conexão avulsa (autocommit).
    ///
    /// # Errors
    /// Falha de SQL, de rede ou do pool.
    pub fn query(&self, sql: &str, params: &[Value]) -> SqlResult<Vec<Row>> {
        self.with_connection(|connection| connection.query(sql, params))
    }

    /// Comando; participa da transação da thread, se houver, senão comita sozinho.
    ///
    /// # Errors
    /// Falha de SQL, de rede ou do pool.
    pub fn execute(&self, sql: &str, params: &[Value]) -> SqlResult<u64> {
        self.with_connection(|connection| connection.execute(sql, params))
    }

    /// Roda `work` com a conexão da transação da thread ou com uma emprestada só para a chamada. Não chame este
    /// `DataSource` de dentro de `work` (a conexão está em uso).
    ///
    /// # Errors
    /// Erro de `work`, do pool ou uso reentrante.
    pub fn with_connection<R>(
        &self,
        work: impl FnOnce(&mut Connection) -> SqlResult<R>,
    ) -> SqlResult<R> {
        let id = self.inner.id;
        let mut work = Some(work);
        let outcome = ACTIVE.with(|active| {
            let mut active = active
                .try_borrow_mut()
                .map_err(|_| SqlError::new("re-entrant use of the transaction connection"))?;
            Ok::<_, SqlError>(
                active
                    .iter_mut()
                    .find(|tx| tx.datasource == id)
                    .and_then(|tx| work.take().map(|work| work(&mut tx.connection))),
            )
        })?;
        match (outcome, work) {
            (Some(result), _) => result,
            (None, Some(work)) => {
                let mut connection = self.inner.pool.acquire()?;
                work(&mut connection)
            }
            (None, None) => Err(SqlError::new("unreachable")),
        }
    }

    /// Roda `work` numa transação: abre uma ou participa da aberta na thread. `Err` marca a transação como só-reverter
    /// (o nível externo reverte e devolve erro mesmo que o trabalho dele tenha dado certo); pânico reverte e segue.
    ///
    /// # Errors
    /// O `Err` de `work`, ou falha ao abrir, inicializar ou comitar.
    pub fn in_transaction<T, E: From<SqlError>>(
        &self,
        work: impl FnOnce() -> Result<T, E>,
    ) -> Result<T, E> {
        let outermost = self.enter()?;
        let mut guard = Guard {
            datasource: self,
            outermost,
            done: false,
        };
        let result = work();
        guard.done = true;
        if result.is_err() {
            self.mark_rollback_only();
        }
        let poisoned = self.leave(outermost)?;
        match result {
            Ok(_) if poisoned => Err(SqlError::new(
                "transaction was marked rollback-only and has been rolled back",
            )
            .into()),
            other => other,
        }
    }

    /// Marca a transação da thread para reverter, sem erro.
    pub fn mark_rollback_only(&self) {
        let id = self.inner.id;
        ACTIVE.with_borrow_mut(|active| {
            if let Some(tx) = active.iter_mut().find(|tx| tx.datasource == id) {
                tx.rollback_only = true;
            }
        });
    }

    /// Se há transação aberta nesta thread para este `DataSource`.
    pub fn in_transaction_now(&self) -> bool {
        let id = self.inner.id;
        ACTIVE.with_borrow(|active| active.iter().any(|tx| tx.datasource == id))
    }

    /// Roda `action` depois do commit da transação externa (descartada se reverter); sem transação, roda já. Ação que
    /// entra em pânico é registrada e não afeta as demais.
    pub fn after_commit(&self, action: impl FnOnce() + Send + 'static) {
        let id = self.inner.id;
        let mut action = Some(Box::new(action) as Hook);
        ACTIVE.with_borrow_mut(|active| {
            if let Some(tx) = active.iter_mut().find(|tx| tx.datasource == id) {
                tx.hooks.extend(action.take());
            }
        });
        if let Some(action) = action {
            run_hook(action);
        }
    }

    /// Abre (ou aprofunda) a transação; `true` se esta é a externa.
    fn enter(&self) -> SqlResult<bool> {
        let id = self.inner.id;
        let nested = ACTIVE.with_borrow_mut(|active| {
            active
                .iter_mut()
                .find(|tx| tx.datasource == id)
                .map(|tx| tx.depth += 1)
                .is_some()
        });
        if nested {
            return Ok(false);
        }
        let mut connection = self.inner.pool.acquire()?;
        connection.begin()?;
        if let Some(initializer) = &self.inner.initializer
            && let Err(error) = initializer(&mut connection)
        {
            let _ = connection.rollback();
            return Err(SqlError::localized(
                ErrorKey::TransactionInitializerFailed,
                &[Arg::Str(error.message().to_owned())],
            ));
        }
        ACTIVE.with_borrow_mut(|active| {
            active.push(Active {
                datasource: id,
                connection,
                depth: 1,
                rollback_only: false,
                hooks: Vec::new(),
            });
        });
        Ok(true)
    }

    /// Sai de um nível; no externo comita (ou reverte). Devolve se a transação estava marcada para reverter.
    fn leave(&self, outermost: bool) -> SqlResult<bool> {
        let id = self.inner.id;
        if !outermost {
            return Ok(ACTIVE.with_borrow_mut(|active| {
                active
                    .iter_mut()
                    .find(|tx| tx.datasource == id)
                    .is_some_and(|tx| {
                        tx.depth -= 1;
                        tx.rollback_only
                    })
            }));
        }
        let Some(mut tx) = ACTIVE.with_borrow_mut(|active| {
            active
                .iter()
                .position(|tx| tx.datasource == id)
                .map(|index| active.remove(index))
        }) else {
            return Ok(false);
        };
        if tx.rollback_only {
            let _ = tx.connection.rollback();
            return Ok(true);
        }
        if let Err(error) = tx.connection.commit() {
            let _ = tx.connection.rollback();
            return Err(SqlError::localized(
                ErrorKey::CommitFailed,
                &[Arg::Str(error.message().to_owned())],
            ));
        }
        let hooks = std::mem::take(&mut tx.hooks);
        drop(tx);
        hooks.into_iter().for_each(run_hook);
        Ok(false)
    }

    /// Reverte à força (pânico no trabalho): descarta a transação da thread.
    fn abandon(&self, outermost: bool) {
        let id = self.inner.id;
        if !outermost {
            ACTIVE.with_borrow_mut(|active| {
                if let Some(tx) = active.iter_mut().find(|tx| tx.datasource == id) {
                    tx.depth -= 1;
                    tx.rollback_only = true;
                }
            });
            return;
        }
        let tx = ACTIVE.with_borrow_mut(|active| {
            active
                .iter()
                .position(|tx| tx.datasource == id)
                .map(|index| active.remove(index))
        });
        if let Some(mut tx) = tx {
            let _ = tx.connection.rollback();
        }
    }
}

fn run_hook(hook: Hook) {
    if catch_unwind(AssertUnwindSafe(hook)).is_err() {
        crate::warn!("after-commit action panicked");
    }
}

/// Reverte e solta a transação se `work` entrar em pânico.
struct Guard<'a> {
    datasource: &'a DataSource,
    outermost: bool,
    done: bool,
}

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        if !self.done {
            self.datasource.abandon(self.outermost);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::sql::Config;
    use crate::persistence::sql::testing::{database_or_skip, datasource, new_database};
    use std::panic;
    use std::sync::atomic::AtomicUsize;
    use std::sync::{Arc, Mutex};

    fn count(config: &Config) -> i64 {
        let mut connection = Connection::connect(config).unwrap();
        connection.simple("select count(*) from item").unwrap()[0]
            .get_at(0)
            .unwrap()
    }

    fn setup() -> Option<(Config, DataSource)> {
        let config = new_database()?;
        let ds = datasource(&config, 1, 5);
        ds.execute("create table item (id int primary key)", &[])
            .unwrap();
        Some((config, ds))
    }

    fn insert(ds: &DataSource, id: i32) -> SqlResult<()> {
        ds.execute("insert into item values ($1)", &[id.into()])
            .map(drop)
    }

    #[test]
    fn nested_write_commits_only_with_the_outermost_transaction() {
        let Some((config, ds)) = setup() else { return };
        ds.in_transaction(|| {
            ds.in_transaction(|| insert(&ds, 1))?;
            assert_eq!(
                count(&config),
                0,
                "uncommitted rows are invisible to others"
            );
            assert_eq!(
                ds.pool().active(),
                1,
                "nested level kept the outermost connection"
            );
            insert(&ds, 2)
        })
        .unwrap();
        assert_eq!(count(&config), 2);
        assert!(!ds.in_transaction_now());
        assert_eq!(ds.pool().active(), 0);
    }

    #[test]
    fn rollback_only_makes_the_outermost_commit_revert() {
        let Some((config, ds)) = setup() else { return };
        let outcome: SqlResult<()> = ds.in_transaction(|| {
            insert(&ds, 1)?;
            // O interno falha e o externo engole o erro: ainda assim reverte.
            let inner: SqlResult<()> = ds.in_transaction(|| Err(SqlError::new("inner")));
            assert!(inner.is_err());
            Ok(())
        });
        assert!(outcome.unwrap_err().message().contains("rollback-only"));
        assert_eq!(count(&config), 0);
    }

    #[test]
    fn err_and_panic_roll_back_and_reach_the_caller_unchanged() {
        let Some((config, ds)) = setup() else { return };
        let failure: SqlResult<()> = ds.in_transaction(|| {
            insert(&ds, 1)?;
            Err(SqlError::new("business"))
        });
        assert_eq!(failure.unwrap_err().message(), "business");
        assert_eq!(count(&config), 0);

        let caught = panic::catch_unwind(AssertUnwindSafe(|| {
            let _: SqlResult<()> = ds.in_transaction(|| {
                insert(&ds, 2)?;
                panic!("boom");
            });
        }));
        let payload = caught.unwrap_err();
        assert_eq!(payload.downcast_ref::<&str>(), Some(&"boom"));
        assert_eq!(count(&config), 0);
        assert!(!ds.in_transaction_now());
        assert_eq!(ds.pool().active(), 0);
    }

    #[test]
    fn initializer_runs_once_per_outermost_transaction_and_can_stop_the_work() {
        let config = database_or_skip!();
        let runs = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&runs);
        let ds = DataSource::with_initializer(
            config.clone(),
            PoolConfig::new("init", 1, 3),
            move |connection| {
                seen.fetch_add(1, Ordering::SeqCst);
                connection
                    .query(
                        "select set_config('app.tenant', $1, true)",
                        &["acme".into()],
                    )
                    .map(drop)
            },
        )
        .unwrap();
        ds.in_transaction(|| {
            ds.in_transaction(|| {
                let rows = ds.query("select current_setting('app.tenant') as t", &[])?;
                assert_eq!(rows[0].get::<String>("t")?, "acme");
                Ok::<_, SqlError>(())
            })
        })
        .unwrap();
        assert_eq!(runs.load(Ordering::SeqCst), 1);

        let failing = DataSource::with_initializer(config, PoolConfig::new("init", 1, 3), |_| {
            Err(SqlError::new("no tenant"))
        })
        .unwrap();
        let worked = Mutex::new(false);
        let outcome: SqlResult<()> = failing.in_transaction(|| {
            *worked.lock().unwrap() = true;
            Ok(())
        });
        assert!(outcome.unwrap_err().message().contains("no tenant"));
        assert!(!*worked.lock().unwrap());
        assert_eq!(failing.pool().active(), 0);
    }

    #[test]
    fn after_commit_runs_only_after_the_outermost_commit() {
        let Some((_, ds)) = setup() else { return };
        let events = Arc::new(Mutex::new(Vec::<&'static str>::new()));
        let log = |text: &'static str| {
            let events = Arc::clone(&events);
            move || events.lock().unwrap().push(text)
        };
        ds.after_commit(log("immediate"));
        ds.in_transaction(|| {
            ds.after_commit(log("outer"));
            ds.in_transaction(|| {
                ds.after_commit(log("inner"));
                ds.after_commit(|| panic!("a failing action does not stop the others"));
                Ok::<_, SqlError>(())
            })?;
            assert_eq!(*events.lock().unwrap(), ["immediate"]);
            Ok::<_, SqlError>(())
        })
        .unwrap();
        assert_eq!(*events.lock().unwrap(), ["immediate", "outer", "inner"]);

        let _: SqlResult<()> = ds.in_transaction(|| {
            ds.after_commit(log("discarded"));
            Err(SqlError::new("rolled back"))
        });
        assert_eq!(events.lock().unwrap().len(), 3);
    }

    #[test]
    fn concurrent_transactions_get_distinct_connections() {
        let Some((config, ds)) = setup() else { return };
        std::thread::scope(|scope| {
            for id in 0..4 {
                let ds = &ds;
                scope.spawn(move || {
                    ds.in_transaction(|| insert(ds, id)).unwrap();
                });
            }
        });
        assert_eq!(count(&config), 4);
        assert_eq!(ds.pool().active(), 0);
    }
}
