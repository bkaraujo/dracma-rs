//! Cache LRU com janela de tempo (`LruCache` e `CacheSettings` do Java), para os documentos por origem.

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

/// Variável de ambiente da janela de validade, em segundos (`br.commons.serializer.cache.ttl.seconds`).
pub const TTL_VARIABLE: &str = "BR_COMMONS_SERIALIZER_CACHE_TTL_SECONDS";
/// Variável de ambiente do número de entradas (`br.commons.serializer.cache.size`).
pub const SIZE_VARIABLE: &str = "BR_COMMONS_SERIALIZER_CACHE_SIZE";
const DEFAULT_TTL_SECONDS: i64 = 60;
const DEFAULT_SIZE: i64 = 256;

/// Os parâmetros, lidos uma vez: mudar exige reiniciar; valor `<= 0` desliga o cache.
struct Settings {
    ttl_nanos: i64,
    size: i64,
}

static SETTINGS: LazyLock<Settings> = LazyLock::new(|| Settings {
    ttl_nanos: number(TTL_VARIABLE, DEFAULT_TTL_SECONDS).saturating_mul(1_000_000_000),
    size: number(SIZE_VARIABLE, DEFAULT_SIZE),
});

fn number(variable: &str, default: i64) -> i64 {
    std::env::var(variable)
        .ok()
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(default)
}

fn nanos() -> u64 {
    static START: LazyLock<Instant> = LazyLock::new(Instant::now);
    u64::try_from(START.elapsed().as_nanos()).unwrap_or(u64::MAX)
}

struct Entry<V> {
    value: V,
    expires_at: u64,
    used: u64,
}

struct State<K, V> {
    entries: HashMap<K, Entry<V>>,
    tick: u64,
}

/// Cache de tamanho limitado (despeja o menos recentemente usado) em que cada entrada expira depois de uma janela.
/// Quem chama calcula o valor e faz [`put`](LruCache::put); duas threads podem calcular o mesmo valor e a segunda
/// sobrescreve, o que é seguro porque o que se guarda é imutável.
pub struct LruCache<K, V> {
    size: i64,
    ttl_nanos: i64,
    clock: Box<dyn Fn() -> u64 + Send + Sync>,
    state: Mutex<State<K, V>>,
}

impl<K: Hash + Eq + Clone, V: Clone> LruCache<K, V> {
    /// Cache com os parâmetros do ambiente e o relógio do sistema.
    pub fn standard() -> Self {
        Self::new(SETTINGS.size, SETTINGS.ttl_nanos, nanos)
    }

    /// Cache de `size` entradas, cada uma válida por `ttl_nanos`, com o relógio `clock` (em nanossegundos).
    pub fn new(size: i64, ttl_nanos: i64, clock: impl Fn() -> u64 + Send + Sync + 'static) -> Self {
        Self {
            size,
            ttl_nanos,
            clock: Box::new(clock),
            state: Mutex::new(State {
                entries: HashMap::new(),
                tick: 0,
            }),
        }
    }

    fn enabled(&self) -> bool {
        self.size > 0 && self.ttl_nanos > 0
    }

    fn lock(&self) -> MutexGuard<'_, State<K, V>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// O valor de `key` dentro da janela, ou `None` (falha). Um `V` que representa ausência (`Option`) é uma resposta.
    pub fn lookup(&self, key: &K) -> Option<V> {
        if !self.enabled() {
            return None;
        }
        let now = (self.clock)();
        let mut state = self.lock();
        state.tick += 1;
        let tick = state.tick;
        match state.entries.get_mut(key) {
            Some(entry) if now < entry.expires_at => {
                entry.used = tick;
                Some(entry.value.clone())
            }
            Some(_) => {
                state.entries.remove(key);
                None
            }
            None => None,
        }
    }

    /// Guarda `value`; passando do limite, sai a entrada menos recente.
    pub fn put(&self, key: K, value: V) {
        if !self.enabled() {
            return;
        }
        let expires_at = (self.clock)().saturating_add(self.ttl_nanos.unsigned_abs());
        let mut state = self.lock();
        state.tick += 1;
        let used = state.tick;
        state.entries.insert(
            key,
            Entry {
                value,
                expires_at,
                used,
            },
        );
        let limit = usize::try_from(self.size).unwrap_or(usize::MAX);
        while state.entries.len() > limit {
            let eldest = state
                .entries
                .iter()
                .min_by_key(|(_, entry)| entry.used)
                .map(|(key, _)| key.clone());
            match eldest {
                Some(eldest) => state.entries.remove(&eldest),
                None => break,
            };
        }
    }

    /// Remove `key`.
    pub fn invalidate(&self, key: &K) {
        self.lock().entries.remove(key);
    }

    /// Quantas entradas guarda (inclusive as vencidas ainda não vistas).
    pub fn size(&self) -> usize {
        self.lock().entries.len()
    }
}

/// Um relógio manual, para testes.
#[cfg(test)]
pub(crate) fn manual_clock() -> (
    std::sync::Arc<std::sync::atomic::AtomicU64>,
    impl Fn() -> u64 + Send + Sync + 'static,
) {
    use std::sync::atomic::{AtomicU64, Ordering};
    let now = std::sync::Arc::new(AtomicU64::new(0));
    let reader = std::sync::Arc::clone(&now);
    (now, move || reader.load(Ordering::SeqCst))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn cache(size: i64, ttl: i64) -> (std::sync::Arc<AtomicU64>, LruCache<String, Option<String>>) {
        let (now, clock) = manual_clock();
        (now, LruCache::new(size, ttl, clock))
    }

    fn key(text: &str) -> String {
        text.to_owned()
    }

    fn some(text: &str) -> Option<String> {
        Some(text.to_owned())
    }

    #[test]
    fn hit_inside_the_window_miss_after_it() {
        let (now, cache) = cache(4, 10);
        cache.put(key("a"), some("1"));
        now.store(9, Ordering::SeqCst);
        assert_eq!(cache.lookup(&key("a")), Some(some("1")));
        now.store(10, Ordering::SeqCst);
        assert_eq!(cache.lookup(&key("a")), None);
        assert_eq!(cache.size(), 0);
    }

    #[test]
    fn evicts_the_least_recently_used() {
        let (_, cache) = cache(2, 100);
        cache.put(key("a"), some("1"));
        cache.put(key("b"), some("2"));
        cache.lookup(&key("a"));
        cache.put(key("c"), some("3"));
        assert_eq!(cache.lookup(&key("a")), Some(some("1")));
        assert_eq!(cache.lookup(&key("b")), None);
        assert_eq!(cache.lookup(&key("c")), Some(some("3")));
    }

    #[test]
    fn none_is_an_answer() {
        let (_, cache) = cache(2, 100);
        cache.put(key("a"), None);
        assert_eq!(cache.lookup(&key("a")), Some(None));
        assert_eq!(cache.lookup(&key("b")), None);
    }

    #[test]
    fn zero_disables() {
        let (_, by_size) = cache(0, 100);
        by_size.put(key("a"), some("1"));
        assert_eq!(by_size.lookup(&key("a")), None);

        let (_, by_ttl) = cache(2, 0);
        by_ttl.put(key("a"), some("1"));
        assert_eq!(by_ttl.lookup(&key("a")), None);
    }

    #[test]
    fn invalidate_removes() {
        let (_, cache) = cache(2, 100);
        cache.put(key("a"), some("1"));
        cache.invalidate(&key("a"));
        assert_eq!(cache.lookup(&key("a")), None);
    }
}
