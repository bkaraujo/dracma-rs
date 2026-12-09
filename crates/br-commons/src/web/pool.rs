//! Pool de threads para atender conexões.

use crate::protocol::http::server::Executor;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

type Job = Box<dyn FnOnce() + Send>;

/// Um número fixo de threads que consomem uma fila; ao ser descartado, as threads terminam depois do que têm na mão.
pub struct ThreadPool {
    sender: Mutex<Option<Sender<Job>>>,
}

impl ThreadPool {
    /// Um pool de `size` threads (no mínimo 1) chamadas `name-N`.
    pub fn new(size: usize, name: &str) -> Self {
        let (sender, receiver) = mpsc::channel::<Job>();
        let receiver = Arc::new(Mutex::new(receiver));
        for index in 0..size.max(1) {
            let receiver = Arc::clone(&receiver);
            let _ = thread::Builder::new()
                .name(format!("{name}-{index}"))
                .spawn(move || {
                    loop {
                        let job = receiver
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .recv();
                        match job {
                            Ok(job) => {
                                // um pânico no trabalho não derruba a thread do pool
                                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job));
                            }
                            Err(_) => break,
                        }
                    }
                });
        }
        Self {
            sender: Mutex::new(Some(sender)),
        }
    }

    /// O tamanho padrão: quatro por núcleo, no mínimo oito.
    pub fn default_size() -> usize {
        thread::available_parallelism()
            .map_or(2, usize::from)
            .saturating_mul(4)
            .max(8)
    }
}

impl Executor for ThreadPool {
    fn execute(&self, job: Box<dyn FnOnce() + Send>) {
        if let Some(sender) = self
            .sender
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            let _ = sender.send(job);
        }
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        self.sender
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    #[test]
    fn runs_every_job_on_a_bounded_set_of_threads_and_survives_panics() {
        let pool = ThreadPool::new(2, "test-pool");
        let done = Arc::new(AtomicUsize::new(0));
        let names = Arc::new(Mutex::new(std::collections::HashSet::new()));
        pool.execute(Box::new(|| panic!("falha isolada")));
        for _ in 0..20 {
            let (done, names) = (Arc::clone(&done), Arc::clone(&names));
            pool.execute(Box::new(move || {
                names
                    .lock()
                    .unwrap()
                    .insert(thread::current().name().unwrap().to_owned());
                done.fetch_add(1, Ordering::SeqCst);
            }));
        }
        for _ in 0..200 {
            if done.load(Ordering::SeqCst) == 20 {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(done.load(Ordering::SeqCst), 20);
        assert!(names.lock().unwrap().len() <= 2);
    }
}
