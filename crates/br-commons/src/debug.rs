//! Tempo de execução para depuração (`br.commons.debug.Execution`).
//!
//! O trabalho sempre roda; o tempo só é escrito quando há um destino ([`set_sink`]). O `logger` liga o
//! destino ao nível DEBUG. O rótulo é a origem da chamada (`arquivo:linha`), no lugar do nome do método que o
//! Java tirava por reflexão.

use crate::meta;
use std::sync::{PoisonError, RwLock};
use std::time::Instant;

/// Escala do tempo medido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scale {
    /// Nanossegundos (`ns`).
    Nanos,
    /// Milissegundos (`ms`).
    Millis,
}

type Sink = Box<dyn Fn(&str) + Send + Sync>;

static SINK: RwLock<Option<Sink>> = RwLock::new(None);

/// Para onde vão as linhas de tempo; `None` desliga.
pub fn set_sink(sink: Option<Sink>) {
    *SINK.write().unwrap_or_else(PoisonError::into_inner) = sink;
}

/// Executa `work` e escreve quanto levou em nanossegundos.
#[track_caller]
pub fn nanos<T>(work: impl FnOnce() -> T) -> T {
    time(Scale::Nanos, work)
}

/// Executa `work` e escreve quanto levou em milissegundos.
#[track_caller]
pub fn millis<T>(work: impl FnOnce() -> T) -> T {
    time(Scale::Millis, work)
}

/// Executa `work` e escreve `arquivo:linha time: N ns|ms` no destino, se houver.
#[track_caller]
pub fn time<T>(scale: Scale, work: impl FnOnce() -> T) -> T {
    let enabled = SINK
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .is_some();
    if !enabled {
        return work();
    }
    let origin = meta::caller();
    let start = Instant::now();
    let result = work();
    let elapsed = start.elapsed();
    let (amount, unit) = match scale {
        Scale::Nanos => (elapsed.as_nanos(), "ns"),
        Scale::Millis => (elapsed.as_millis(), "ms"),
    };
    if let Some(sink) = SINK.read().unwrap_or_else(PoisonError::into_inner).as_ref() {
        sink(&format!(
            "{}:{} time: {amount} {unit}",
            origin.file, origin.line
        ));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    fn run_every_variant(runs: &mut i32) {
        assert_eq!(
            nanos(|| {
                *runs += 1;
                *runs
            }),
            1
        );
        assert_eq!(
            millis(|| {
                *runs += 1;
                *runs
            }),
            2
        );
        assert_eq!(
            time(Scale::Nanos, || {
                *runs += 1;
                *runs
            }),
            3
        );
        assert_eq!(
            time(Scale::Millis, || {
                *runs += 1;
                *runs
            }),
            4
        );
    }

    /// Um só teste: o destino é global.
    #[test]
    fn the_work_always_runs_and_its_time_is_written_only_with_a_sink() {
        let _guard = crate::testing::lock();
        let mut runs = 0;
        set_sink(None);
        run_every_variant(&mut runs);
        assert_eq!(runs, 4);

        let written = Arc::new(Mutex::new(Vec::<String>::new()));
        let target = Arc::clone(&written);
        set_sink(Some(Box::new(move |line| {
            target.lock().unwrap().push(line.to_owned())
        })));
        runs = 0;
        run_every_variant(&mut runs);
        set_sink(None);

        let lines = written.lock().unwrap();
        assert_eq!(runs, 4);
        assert_eq!(lines.len(), 4, "{lines:?}");
        assert_eq!(
            lines.iter().filter(|line| line.ends_with(" ms")).count(),
            2,
            "{lines:?}"
        );
        assert!(
            lines
                .iter()
                .all(|line| line.contains("debug.rs:") && line.contains(" time: ")),
            "{lines:?}"
        );
    }
}
