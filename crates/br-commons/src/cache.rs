//! Cache particionado em memória, com escritor único (`br.commons.cache`).
//!
//! Diferenças em relação ao Java: não há memória off-heap (`NativeCache`/`MemorySegment`); as partições guardam os
//! próprios modelos (`T: Clone`), então `CacheRegion::size/write/read` e a compactação não existem. Mantidos:
//!
//! - Leituras direto da memória; escritas ([`Cache::load`], [`Cache::upsert`], [`Cache::evict`]...) na thread única
//!   `cache-worker` (alimentada por um `mpsc`), que as serializa. Devolvem um [`Pending`] (o `CompletableFuture`).
//! - Resultados são valores (`Result<_, String>`), nunca pânico: quem publica está na própria transação.
//! - Uma leitura logo após [`Cache::load`] espera o preenchimento até [`POPULATE_TIMEOUT`].
//! - [`CacheServer`] é um [`Lifecycle`]: `initialize` sobe o worker; `terminate` roda o pendente, libera as regiões
//!   (leituras e escritas passam a falhar com `cacheRegionClosed`) e encerra a thread.

use crate::business::BusinessError;
use crate::locale::{ErrorKey, Errors, Value};
use crate::module::Lifecycle;
use std::collections::{BTreeMap, HashMap};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, RwLock};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// Quanto uma leitura espera um preenchimento em andamento.
pub const POPULATE_TIMEOUT: Duration = Duration::from_secs(2);
const AWAIT: Duration = Duration::from_secs(10);

/// Resultado de uma escrita.
pub type Outcome = Result<(), String>;

fn text(key: ErrorKey, args: &[Value]) -> String {
    Errors::message(key, args).value().to_owned()
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Uma região do [`CacheServer`]: o que guarda e de onde vem.
pub trait CacheRegion<T>: Send + Sync + 'static {
    /// Aparece nas mensagens, ex.: `CART` em "Not found: CART:<id>".
    fn name(&self) -> String;

    /// Lê uma partição da fonte da verdade (banco, serviço...) quando ela é carregada.
    fn load(&self, partition: &str) -> Vec<T>;

    /// A chave do modelo.
    fn key(&self, model: &T) -> String;
}

/// O veredito de uma escrita, que chega depois (`CompletableFuture`).
pub struct Pending(Receiver<Outcome>);

impl Pending {
    fn done(outcome: Outcome) -> Self {
        let (sender, receiver) = mpsc::channel();
        let _ = sender.send(outcome);
        Self(receiver)
    }

    /// Espera o veredito.
    pub fn join(self) -> Outcome {
        self.0
            .recv()
            .unwrap_or_else(|_| Err(text(ErrorKey::CacheWorkerNotRunning, &[])))
    }

    fn join_timeout(self, timeout: Duration) -> Outcome {
        self.0.recv_timeout(timeout).unwrap_or_else(|e| {
            Err(text(
                ErrorKey::CacheWorkerBusy,
                &[Value::Str(e.to_string())],
            ))
        })
    }

    /// O primeiro erro de `all`, se houver.
    fn first_failure(all: Vec<Pending>) -> Outcome {
        let mut first = Ok(());
        for pending in all {
            let outcome = pending.join();
            if first.is_ok() {
                first = outcome;
            }
        }
        first
    }
}

type Job = Box<dyn FnOnce() + Send>;

/// A thread única que serializa as escritas.
#[derive(Default)]
struct Worker {
    state: Mutex<WorkerState>,
}

#[derive(Default)]
struct WorkerState {
    sender: Option<Sender<Job>>,
    thread: Option<JoinHandle<()>>,
}

impl Worker {
    fn start(&self) {
        let mut state = lock(&self.state);
        if state.sender.is_some() {
            return;
        }
        let (sender, receiver) = mpsc::channel::<Job>();
        state.thread = thread::Builder::new()
            .name("cache-worker".to_owned())
            .spawn(move || {
                for job in receiver {
                    job();
                }
            })
            .ok();
        state.sender = Some(sender);
    }

    fn running(&self) -> bool {
        lock(&self.state).sender.is_some()
    }

    /// Roda `task` no worker; pânico vira falha. Fora de `start`..`stop` a tarefa é recusada.
    fn submit(&self, task: impl FnOnce() -> Outcome + Send + 'static) -> Pending {
        let state = lock(&self.state);
        let Some(sender) = state.sender.as_ref() else {
            return Pending::done(Err(text(ErrorKey::CacheWorkerNotRunning, &[])));
        };
        let (reply, receiver) = mpsc::channel();
        let job: Job = Box::new(move || {
            let outcome = catch_unwind(AssertUnwindSafe(task)).unwrap_or_else(|_| {
                crate::error!("Cache worker task failed");
                Err("cache worker task panicked".to_owned())
            });
            let _ = reply.send(outcome);
        });
        if sender.send(job).is_err() {
            return Pending::done(Err(text(ErrorKey::CacheWorkerNotRunning, &[])));
        }
        Pending(receiver)
    }

    /// Espera o pendente sem parar: a tarefa marcadora é FIFO.
    fn wait_for_pending(&self) -> Outcome {
        self.submit(|| Ok(())).join_timeout(AWAIT)
    }

    /// Roda o que está na fila e encerra a thread; um novo `start` cria outra.
    fn stop(&self) -> Outcome {
        let (sender, thread) = {
            let mut state = lock(&self.state);
            (state.sender.take(), state.thread.take())
        };
        drop(sender);
        let panicked = thread.is_some_and(|thread| thread.join().is_err());
        if panicked {
            return Err(text(
                ErrorKey::CacheWorkerNotTerminated,
                &[Value::Str(AWAIT.as_secs().to_string())],
            ));
        }
        Ok(())
    }
}

/// Uma partição: modelos na ordem de carga; `upsert` de chave existente mantém a posição.
struct Partition<T> {
    sequence: u64,
    positions: HashMap<String, u64>,
    items: BTreeMap<u64, T>,
}

impl<T> Partition<T> {
    fn new() -> Self {
        Self {
            sequence: 0,
            positions: HashMap::new(),
            items: BTreeMap::new(),
        }
    }

    fn put(&mut self, key: String, model: T) {
        let position = *self.positions.entry(key).or_insert_with(|| {
            self.sequence += 1;
            self.sequence
        });
        self.items.insert(position, model);
    }

    fn remove(&mut self, key: &str) {
        if let Some(position) = self.positions.remove(key) {
            self.items.remove(&position);
        }
    }
}

enum Slot<T> {
    Filling,
    Ready(Partition<T>),
    Closed,
}

/// A partição de um `load`: leitores esperam o preenchimento; `unload`/recarga a fecham.
struct Cell<T> {
    slot: Mutex<Slot<T>>,
    filled: Condvar,
}

impl<T> Cell<T> {
    fn new() -> Self {
        Self {
            slot: Mutex::new(Slot::Filling),
            filled: Condvar::new(),
        }
    }

    fn set(&self, slot: Slot<T>) {
        *lock(&self.slot) = slot;
        self.filled.notify_all();
    }

    fn close(&self) {
        self.set(Slot::Closed);
    }
}

/// Leitura de uma célula: a partição, `Closed` (fechada sob o leitor) ou tempo esgotado.
enum Read<R> {
    Value(R),
    Closed,
    TimedOut,
}

struct Inner<T> {
    worker: Arc<Worker>,
    region: Arc<dyn CacheRegion<T>>,
    prefix: String,
    closed: AtomicBool,
    partitions: RwLock<HashMap<String, Arc<Cell<T>>>>,
}

/// Proxy de uma [`CacheRegion`] dentro do [`CacheServer`]: lê direto da memória, escreve no worker. A região se divide
/// em partições independentes, um texto opaco escolhido por quem chama (inquilino, conta, usuário...).
pub struct Cache<T> {
    inner: Arc<Inner<T>>,
}

impl<T: Clone + Send + 'static> Cache<T> {
    fn new(worker: Arc<Worker>, region: Arc<dyn CacheRegion<T>>) -> Self {
        let prefix = format!("{}:", region.name());
        Self {
            inner: Arc::new(Inner {
                worker,
                region,
                prefix,
                closed: AtomicBool::new(false),
                partitions: RwLock::default(),
            }),
        }
    }

    fn is_closed(&self) -> bool {
        self.inner.closed.load(Ordering::Acquire)
    }

    fn closed_failure(&self) -> String {
        text(
            ErrorKey::CacheRegionClosed,
            &[Value::Str(self.inner.region.name())],
        )
    }

    fn not_found(&self, key: &str) -> String {
        text(
            ErrorKey::CacheNotFound,
            &[Value::Str(format!("{}{key}", self.inner.prefix))],
        )
    }

    fn cell(&self, partition: &str) -> Option<Arc<Cell<T>>> {
        self.inner
            .partitions
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(partition)
            .cloned()
    }

    /// Preenche a partição no worker. Antes de [`CacheServer::initialize`] falha na hora, sem registrar nada: uma
    /// partição sem worker para preenchê-la seguraria os leitores pelo tempo do preenchimento.
    pub fn load(&self, partition: &str) -> Pending {
        if self.is_closed() {
            return Pending::done(Err(self.closed_failure()));
        }
        if !self.inner.worker.running() {
            return Pending::done(Err(text(ErrorKey::CacheWorkerNotRunning, &[])));
        }
        let cell = Arc::new(Cell::new());
        let previous = self
            .inner
            .partitions
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(partition.to_owned(), cell.clone());
        // Recarregar substitui a partição: a antiga fecha (leitores com ela na mão releem do registro).
        if let Some(previous) = previous {
            previous.close();
        }

        let inner = self.inner.clone();
        let partition = partition.to_owned();
        self.inner.worker.submit(move || {
            let loaded = catch_unwind(AssertUnwindSafe(|| inner.region.load(&partition)));
            let Ok(models) = loaded else {
                cell.set(Slot::Ready(Partition::new()));
                return Err(text(
                    ErrorKey::CachePopulateIncomplete,
                    &[
                        Value::Str(partition),
                        Value::Str("region load panicked".to_owned()),
                    ],
                ));
            };
            let mut data = Partition::new();
            for model in models {
                data.put(inner.region.key(&model), model);
            }
            cell.set(Slot::Ready(data));
            Ok(())
        })
    }

    /// Libera a partição; descarregar o que não está carregado não é erro.
    pub fn unload(&self, partition: &str) -> Pending {
        let removed = self
            .inner
            .partitions
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(partition);
        if let Some(cell) = removed {
            cell.close();
        }
        Pending::done(Ok(()))
    }

    /// Libera todas as partições.
    pub fn unload_all(&self) -> Pending {
        let names: Vec<String> = self
            .inner
            .partitions
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .keys()
            .cloned()
            .collect();
        let all = names.iter().map(|name| self.unload(name)).collect();
        Pending::done(Pending::first_failure(all))
    }

    /// Libera a região de vez (chamado por [`CacheServer::terminate`]).
    fn close(&self) -> Pending {
        self.inner.closed.store(true, Ordering::Release);
        self.unload_all()
    }

    /// Insere ou troca o modelo.
    pub fn upsert(&self, partition: &str, model: T) -> Pending {
        let key = self.inner.region.key(&model);
        self.mutate(partition, move |data| data.put(key, model))
    }

    /// Remove a chave da partição.
    pub fn evict(&self, partition: &str, key: &str) -> Pending {
        let key = key.to_owned();
        self.mutate(partition, move |data| data.remove(&key))
    }

    /// Remove a chave de todas as partições.
    pub fn evict_everywhere(&self, key: &str) -> Pending {
        if self.is_closed() {
            return Pending::done(Err(self.closed_failure()));
        }
        let names: Vec<String> = self
            .inner
            .partitions
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .keys()
            .cloned()
            .collect();
        let all = names.iter().map(|name| self.evict(name, key)).collect();
        Pending::done(Pending::first_failure(all))
    }

    fn mutate(
        &self,
        partition: &str,
        action: impl FnOnce(&mut Partition<T>) + Send + 'static,
    ) -> Pending {
        if self.is_closed() {
            return Pending::done(Err(self.closed_failure()));
        }
        let Some(cell) = self.cell(partition) else {
            return Pending::done(Ok(()));
        };
        self.inner.worker.submit(move || {
            if let Slot::Ready(data) = &mut *lock(&cell.slot) {
                action(data);
            }
            Ok(())
        })
    }

    /// Os modelos da partição, na ordem de carga; partição não carregada é lista vazia. A lista é de quem chama.
    pub fn list(&self, partition: &str) -> Result<Vec<T>, String> {
        if self.is_closed() {
            return Err(self.closed_failure());
        }
        match self.read(partition, |data| data.items.values().cloned().collect()) {
            Ok(Some(models)) => Ok(models),
            Ok(None) => Ok(Vec::new()),
            Err(error) => Err(error),
        }
    }

    /// O modelo da chave, ou `cacheNotFound` (com o prefixo da região).
    pub fn find(&self, partition: &str, key: &str) -> Result<T, String> {
        if self.is_closed() {
            return Err(self.closed_failure());
        }
        let found = self.read(partition, |data| {
            data.positions
                .get(key)
                .and_then(|position| data.items.get(position))
                .cloned()
        });
        match found {
            Ok(Some(Some(model))) => Ok(model),
            Ok(_) => Err(self.not_found(key)),
            Err(error) => Err(error),
        }
    }

    /// `Ok(None)`: ausência (não carregada ou fechada de novo sob o leitor). Uma partição fechada sob o leitor é
    /// relida uma vez do registro.
    fn read<R>(
        &self,
        partition: &str,
        extract: impl Fn(&Partition<T>) -> R,
    ) -> Result<Option<R>, String> {
        for _ in 0..2 {
            let Some(cell) = self.cell(partition) else {
                return Ok(None);
            };
            match Self::await_cell(&cell, &extract) {
                Read::Value(value) => return Ok(Some(value)),
                Read::TimedOut => {
                    crate::debug!("Cache populate timeout for {partition}");
                    return Err(text(
                        ErrorKey::CachePopulateTimeout,
                        &[Value::Str(partition.to_owned())],
                    ));
                }
                Read::Closed => {}
            }
        }
        if self.is_closed() {
            return Err(self.closed_failure());
        }
        Ok(None)
    }

    fn await_cell<R>(cell: &Cell<T>, extract: &impl Fn(&Partition<T>) -> R) -> Read<R> {
        let guard = lock(&cell.slot);
        let (guard, wait) = cell
            .filled
            .wait_timeout_while(guard, POPULATE_TIMEOUT, |slot| {
                matches!(slot, Slot::Filling)
            })
            .unwrap_or_else(PoisonError::into_inner);
        match &*guard {
            Slot::Ready(data) => Read::Value(extract(data)),
            Slot::Closed => Read::Closed,
            Slot::Filling if wait.timed_out() => Read::TimedOut,
            Slot::Filling => Read::Closed,
        }
    }
}

trait Closable: Send + Sync {
    fn close(&self) -> Pending;
}

impl<T: Clone + Send + 'static> Closable for Cache<T> {
    fn close(&self) -> Pending {
        Cache::close(self)
    }
}

/// Cache como módulo da aplicação: cada [`CacheRegion`] é registrada com [`CacheServer::register`], que devolve o seu
/// [`Cache`]. Antes de `initialize` as escritas falham; registrar é permitido a qualquer hora.
#[derive(Default)]
pub struct CacheServer {
    worker: Arc<Worker>,
    caches: Mutex<Vec<Arc<dyn Closable>>>,
}

impl CacheServer {
    /// Servidor parado.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registra a região e devolve o seu cache.
    pub fn register<T: Clone + Send + 'static>(
        &self,
        region: impl CacheRegion<T>,
    ) -> Arc<Cache<T>> {
        let cache = Arc::new(Cache::new(self.worker.clone(), Arc::new(region)));
        lock(&self.caches).push(cache.clone());
        cache
    }

    /// Espera as escritas já enviadas (testes, diagnóstico), sem parar.
    pub fn wait_for_pending(&self) -> Outcome {
        self.worker.wait_for_pending()
    }
}

impl Lifecycle for CacheServer {
    fn initialize(&mut self) -> Result<(), BusinessError> {
        self.worker.start();
        Ok(())
    }

    fn terminate(&mut self) -> Result<(), BusinessError> {
        if let Err(error) = self.worker.wait_for_pending() {
            crate::warn!("Cache server: {error}");
        }
        let caches = std::mem::take(&mut *lock(&self.caches));
        for cache in caches {
            if let Err(error) = cache.close().join() {
                crate::warn!("Cache unload failed: {error}");
            }
        }
        self.worker.stop().map_err(BusinessError::Infrastructure)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct Item {
        id: String,
        amount: i64,
    }

    fn item(amount: i64) -> Item {
        Item {
            id: crate::strings::uuid(),
            amount,
        }
    }

    struct ItemRegion(HashMap<String, Vec<Item>>);

    impl CacheRegion<Item> for ItemRegion {
        fn name(&self) -> String {
            "TEST".to_owned()
        }
        fn load(&self, partition: &str) -> Vec<Item> {
            self.0.get(partition).cloned().unwrap_or_default()
        }
        fn key(&self, model: &Item) -> String {
            model.id.clone()
        }
    }

    fn source(parts: &[(&str, Vec<Item>)]) -> ItemRegion {
        ItemRegion(
            parts
                .iter()
                .map(|(k, v)| ((*k).to_owned(), v.clone()))
                .collect(),
        )
    }

    fn started() -> CacheServer {
        let mut server = CacheServer::new();
        assert!(server.initialize().is_ok());
        server
    }

    fn not_found(key: &str) -> String {
        text(
            ErrorKey::CacheNotFound,
            &[Value::Str(format!("TEST:{key}"))],
        )
    }

    #[test]
    fn find_list_upsert_evict_and_partitions() {
        let mut server = started();
        let (one, two, three) = (item(10), item(20), item(30));
        let cache = server.register(source(&[
            ("east", vec![one.clone(), two.clone()]),
            ("west", vec![three.clone()]),
        ]));
        assert!(cache.load("east").join().is_ok());
        assert!(cache.load("west").join().is_ok());

        assert_eq!(cache.find("east", &two.id), Ok(two.clone()));
        assert_eq!(cache.list("east"), Ok(vec![one.clone(), two.clone()]));
        assert_eq!(cache.list("west"), Ok(vec![three.clone()]));
        assert_eq!(cache.find("east", &three.id), Err(not_found(&three.id)));
        assert_eq!(cache.list("nowhere"), Ok(Vec::new()));
        assert_eq!(cache.find("nowhere", "x"), Err(not_found("x")));

        let added = item(99);
        assert!(cache.upsert("east", added.clone()).join().is_ok());
        let updated = Item {
            amount: 11,
            ..one.clone()
        };
        assert!(cache.upsert("east", updated.clone()).join().is_ok());
        assert_eq!(
            cache.list("east"),
            Ok(vec![updated.clone(), two.clone(), added.clone()])
        );

        assert!(cache.evict("east", &one.id).join().is_ok());
        assert!(cache.find("east", &one.id).is_err());

        assert!(cache.evict_everywhere(&three.id).join().is_ok());
        assert!(cache.list("west").is_ok_and(|l| l.is_empty()));

        assert!(cache.unload("east").join().is_ok());
        assert!(cache.list("east").is_ok_and(|l| l.is_empty()));
        assert!(cache.unload("east").join().is_ok());
        assert!(server.terminate().is_ok());
    }

    #[test]
    fn terminate_releases_regions_and_reads_fail() {
        let mut server = started();
        let stored = item(10);
        let cache = server.register(source(&[("east", vec![stored.clone()])]));
        assert!(cache.load("east").join().is_ok());

        assert!(server.terminate().is_ok());

        let released = text(
            ErrorKey::CacheRegionClosed,
            &[Value::Str("TEST".to_owned())],
        );
        assert_eq!(cache.find("east", &stored.id), Err(released.clone()));
        assert_eq!(cache.list("east"), Err(released.clone()));
        assert_eq!(cache.upsert("east", stored).join(), Err(released.clone()));
        assert_eq!(cache.load("east").join(), Err(released));
    }

    /// Regressão: um `load` antes de `initialize` registrava uma partição nunca preenchida; a leitura esperava 2 s.
    #[test]
    fn load_before_initialize_fails_at_once() {
        let server = CacheServer::new();
        let stored = item(10);
        let cache = server.register(source(&[("east", vec![stored.clone()])]));

        assert_eq!(
            cache.load("east").join(),
            Err(text(ErrorKey::CacheWorkerNotRunning, &[]))
        );
        let start = Instant::now();
        assert_eq!(cache.find("east", &stored.id), Err(not_found(&stored.id)));
        assert!(cache.list("east").is_ok_and(|l| l.is_empty()));
        assert!(start.elapsed() < Duration::from_secs(1));
    }

    /// Regressão (C9): leitura em corrida com `unload`/recarga nunca falha nem acusa falta indevida.
    #[test]
    fn reads_racing_reload_and_unload_never_fail() {
        let mut server = started();
        let items: Vec<Item> = (0..200).map(item).collect();
        let probe = items[100].clone();
        let cache = server.register(source(&[("east", items)]));
        assert!(cache.load("east").join().is_ok());
        let stop = Arc::new(AtomicBool::new(false));
        let readers: Vec<_> = (0..4)
            .map(|_| {
                let (cache, stop, id) = (cache.clone(), stop.clone(), probe.id.clone());
                thread::spawn(move || {
                    let mut errors = Vec::new();
                    while !stop.load(Ordering::Relaxed) {
                        if let Err(e) = cache.list("east") {
                            errors.push(e);
                        }
                        // ausente só enquanto descarregada; erro de outra natureza é falha
                        if let Err(e) = cache.find("east", &id)
                            && e != not_found(&id)
                        {
                            errors.push(e);
                        }
                    }
                    errors
                })
            })
            .collect();
        for _ in 0..50 {
            assert!(cache.load("east").join().is_ok());
            assert!(cache.unload("east").join().is_ok());
        }
        stop.store(true, Ordering::Relaxed);
        for reader in readers {
            assert_eq!(reader.join().unwrap_or_default(), Vec::<String>::new());
        }
        assert!(server.terminate().is_ok());
    }
}
