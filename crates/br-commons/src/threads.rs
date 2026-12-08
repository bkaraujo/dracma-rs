//! Threads, travas, espera e interrupção (`br.commons.Threads`).
//!
//! Rust não tem `Thread.interrupt`: aqui a interrupção é cooperativa. [`interrupt`] marca a thread e a acorda;
//! [`sleep`] e [`Latch::wait`] voltam cedo e **mantêm** a marca, para o laço que os chama ver
//! [`is_interrupted`] e parar. Também não há threads virtuais nem nome mutável: [`spawn`] e [`spawn_named`]
//! cobrem `virtual`, `daemon` e `detached` (toda thread termina com o processo).

use std::collections::HashSet;
use std::sync::{Condvar, LazyLock, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle, Thread, ThreadId};
use std::time::{Duration, Instant};

static INTERRUPTED: LazyLock<Mutex<HashSet<ThreadId>>> = LazyLock::new(Mutex::default);

fn flags() -> MutexGuard<'static, HashSet<ThreadId>> {
    INTERRUPTED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Marca `thread` como interrompida e a acorda se estiver em [`sleep`] ou [`Latch::wait`].
pub fn interrupt(thread: &Thread) {
    flags().insert(thread.id());
    thread.unpark();
}

/// Marca a thread atual como interrompida.
pub fn interrupt_current() {
    interrupt(&thread::current());
}

/// Se a thread atual está interrompida; a marca fica.
pub fn is_interrupted() -> bool {
    flags().contains(&thread::current().id())
}

/// Se a thread atual estava interrompida; a marca é limpa.
pub fn interrupted() -> bool {
    flags().remove(&thread::current().id())
}

/// Dorme `millis` milissegundos; uma interrupção acorda antes e a marca fica.
pub fn sleep(millis: u64) {
    let deadline = Instant::now() + Duration::from_millis(millis);
    loop {
        if is_interrupted() {
            return;
        }
        let now = Instant::now();
        if now >= deadline {
            return;
        }
        thread::park_timeout(deadline - now);
    }
}

/// Executa `action` com `mutex` travado; trava envenenada por pânico anterior é retomada.
pub fn locked<T, R>(mutex: &Mutex<T>, action: impl FnOnce(&mut T) -> R) -> R {
    let mut guard = mutex.lock().unwrap_or_else(PoisonError::into_inner);
    action(&mut guard)
}

/// Executa `task` em uma thread nova.
pub fn spawn<T: Send + 'static>(task: impl FnOnce() -> T + Send + 'static) -> JoinHandle<T> {
    thread::spawn(task)
}

/// Executa `task` em uma thread nova chamada `name`.
pub fn spawn_named<T: Send + 'static>(
    name: &str,
    task: impl FnOnce() -> T + Send + 'static,
) -> std::io::Result<JoinHandle<T>> {
    thread::Builder::new().name(name.to_owned()).spawn(task)
}

/// O nome da thread atual; vazio se não tiver.
pub fn name() -> String {
    thread::current().name().unwrap_or_default().to_owned()
}

/// O resultado de `task`; `None` se ela entrou em pânico.
pub fn result<T>(task: JoinHandle<T>) -> Option<T> {
    task.join().ok()
}

/// Contador que libera quem espera quando chega a zero (`CountDownLatch`).
#[derive(Debug)]
pub struct Latch {
    count: Mutex<usize>,
    zero: Condvar,
}

impl Latch {
    /// Um contador em `count`.
    pub fn new(count: usize) -> Self {
        Self {
            count: Mutex::new(count),
            zero: Condvar::new(),
        }
    }

    /// Diminui um; em zero, libera quem espera.
    pub fn count_down(&self) {
        let mut count = self.count.lock().unwrap_or_else(PoisonError::into_inner);
        *count = count.saturating_sub(1);
        if *count == 0 {
            self.zero.notify_all();
        }
    }

    /// Quanto falta.
    pub fn count(&self) -> usize {
        *self.count.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Espera o zero; uma interrupção encerra a espera e a marca fica.
    pub fn wait(&self) {
        while !self.wait_for(Duration::from_millis(10)) {
            if is_interrupted() {
                return;
            }
        }
    }

    /// Espera o zero por até `timeout`; diz se chegou.
    pub fn wait_for(&self, timeout: Duration) -> bool {
        let count = self.count.lock().unwrap_or_else(PoisonError::into_inner);
        let (count, _) = self
            .zero
            .wait_timeout_while(count, timeout, |c| *c > 0)
            .unwrap_or_else(PoisonError::into_inner);
        *count == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    const FIVE_SECONDS: Duration = Duration::from_secs(5);

    #[test]
    fn sleep_and_wait_return_when_done() {
        sleep(1);
        Latch::new(0).wait();
    }

    /// Regressão (C11): um sono interrompido engolia a interrupção.
    #[test]
    fn an_interrupted_sleep_or_wait_keeps_the_flag() {
        interrupt_current();
        sleep(60_000);
        assert!(is_interrupted());
        Latch::new(1).wait();
        assert!(interrupted());
        assert!(!is_interrupted());
    }

    #[test]
    fn locked_holds_the_lock_only_while_running() {
        let mutex = Mutex::new(0);
        assert_eq!(
            locked(&mutex, |value| {
                assert!(mutex.try_lock().is_err());
                *value += 1;
                "done"
            }),
            "done"
        );
        assert!(mutex.try_lock().is_ok());
    }

    #[test]
    fn a_poisoned_lock_is_taken_back() {
        let mutex = Arc::new(Mutex::new(1));
        let poisoner = Arc::clone(&mutex);
        let _ = thread::spawn(move || {
            let _guard = poisoner.lock();
            panic!("poison");
        })
        .join();
        assert_eq!(locked(&mutex, |value| *value), 1);
    }

    #[test]
    fn spawned_tasks_run_and_keep_their_name() {
        let ran = Arc::new(Latch::new(2));
        let first = Arc::clone(&ran);
        let second = Arc::clone(&ran);
        spawn(move || first.count_down());
        let named = spawn_named("named", move || {
            second.count_down();
            name()
        })
        .unwrap();
        assert!(ran.wait_for(FIVE_SECONDS));
        assert_eq!(result(named), Some("named".to_owned()));
        assert_eq!(result(spawn(|| "value")), Some("value"));
    }

    #[test]
    fn a_failed_task_has_no_result() {
        assert_eq!(result(spawn(|| -> i32 { panic!("failed") })), None);
    }

    #[test]
    fn interrupt_reaches_the_thread() {
        let woke = Arc::new(Latch::new(1));
        let signal = Arc::clone(&woke);
        let sleeper = spawn(move || {
            sleep(60_000);
            signal.count_down();
        });
        interrupt(sleeper.thread());
        assert!(woke.wait_for(FIVE_SECONDS));
    }

    #[test]
    fn interrupt_without_argument_targets_the_current_thread() {
        let done = Arc::new(Latch::new(1));
        let signal = Arc::clone(&done);
        spawn(move || {
            interrupt_current();
            while !is_interrupted() {
                std::hint::spin_loop();
            }
            signal.count_down();
        });
        assert!(done.wait_for(FIVE_SECONDS));
    }
}
