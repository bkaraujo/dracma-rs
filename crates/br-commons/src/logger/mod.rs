//! Log (`br.commons.Logger` e `br.commons.logger`).
//!
//! Um registro por chamada, entregue pelo [`LogForwarder`] a todos os canais ([`LogChannel`]). Quem decide emitir é
//! o portão: o nível efetivo da classe (pacote configurado, ou o global) deixa a mensagem passar?
//!
//! Diferenças em relação ao Java:
//!
//! - A classe de origem não vem de `StackWalker`: os macros [`verbose!`], [`trace!`], [`debug!`], [`info!`], [`warn!`],
//!   [`error!`] e [`fatal!`] passam `module_path!()` (o "pacote", com `::` equivalente a `.`) e `arquivo:linha`.
//! - A mensagem é um `format!` calculado só depois do portão.
//! - Configuração por ambiente, no lugar de propriedades do sistema: `BR_COMMONS_LOG_LEVEL=debug` e
//!   `BR_COMMONS_LOG_LEVELS=pacote=nivel,outro=nivel`.
//! - Não há ponte JUL/SLF4J: o análogo seria uma ponte de `panic`, que fica a cargo de quem sobe a aplicação
//!   ([`log_panics`] instala uma).
//! - `fatal` não encerra o processo (como a adaptação já feita no Java); acrescenta a origem à mensagem.

pub mod channel;
pub mod filter;
pub mod forwarder;
pub mod level;
pub mod mdc;
pub mod record;

pub use channel::{ConsoleChannel, FileChannel, LogChannel, RollingFileChannel};
pub use filter::LogFilter;
pub use forwarder::{LineForwarder, LogForwarder};
pub use level::LogLevel;
pub use record::LogRecord;

use crate::chrono::time;
use crate::debug;
use crate::meta::StackFrame;
use std::sync::{Arc, LazyLock, Once, PoisonError, RwLock};

/// Variável com o nível global.
pub const LEVEL_VARIABLE: &str = "BR_COMMONS_LOG_LEVEL";
/// Variável com os níveis por pacote: `a.b=debug,c=warn`.
pub const LEVELS_VARIABLE: &str = "BR_COMMONS_LOG_LEVELS";

struct State {
    filter: LogFilter,
    channels: RwLock<Vec<Arc<dyn LogChannel>>>,
    forwarder: Box<dyn LogForwarder>,
}

static STATE: LazyLock<State> = LazyLock::new(|| {
    let state = State {
        filter: LogFilter::new(LogLevel::Info),
        channels: RwLock::new(vec![Arc::new(ConsoleChannel)]),
        forwarder: Box::new(LineForwarder),
    };
    configure(
        &state.filter,
        std::env::var(LEVEL_VARIABLE).ok().as_deref(),
        std::env::var(LEVELS_VARIABLE).ok().as_deref(),
    );
    state
});

static WIRED: Once = Once::new();

fn state() -> &'static State {
    let state = &*STATE;
    WIRED.call_once(refresh_debug_sink);
    state
}

/// Aplica a configuração de ambiente; valor inválido é avisado em `stderr` e ignorado.
fn configure(filter: &LogFilter, global: Option<&str>, packages: Option<&str>) {
    if let Some(global) = global {
        match LogLevel::parse(global) {
            Some(level) => filter.set_level(level),
            None => eprintln!("Nível de log inválido em {LEVEL_VARIABLE}: {global}"),
        }
    }
    for entry in packages.unwrap_or_default().split(',') {
        let entry = entry.trim();
        if entry.is_empty() {
            continue;
        }
        match entry
            .split_once('=')
            .and_then(|(name, level)| LogLevel::parse(level).map(|level| (name.trim(), level)))
        {
            Some((name, level)) if !name.is_empty() => filter.set_package_level(name, level),
            _ => eprintln!("Nível de log inválido em {LEVELS_VARIABLE}: {entry}"),
        }
    }
}

/// Liga o log (e o destino de [`debug`]) desde já; sem isto, acontece na primeira chamada.
pub fn init() {
    let _ = state();
}

/// O destino de [`debug::time`] só existe enquanto o DEBUG pode sair em algum lugar: sem ele o trabalho roda sem medir.
fn refresh_debug_sink() {
    let state = &*STATE;
    let on = LogLevel::Debug.reaches(state.filter.level())
        || state.filter.any_package_reaches(LogLevel::Debug);
    if on {
        debug::set_sink(Some(Box::new(|line| {
            let frame = StackFrame {
                file: file!(),
                line: line!(),
                column: column!(),
            };
            emit(LogLevel::Debug, "br_commons.debug", frame, &|| {
                line.to_owned()
            });
        })));
    } else {
        debug::set_sink(None);
    }
}

/// O nível global.
pub fn level() -> LogLevel {
    state().filter.level()
}

/// Define o nível global.
pub fn set_level(level: LogLevel) {
    state().filter.set_level(level);
    refresh_debug_sink();
}

/// O nível efetivo de um pacote ou classe, com herança hierárquica.
pub fn package_level(package: &str) -> LogLevel {
    state().filter.effective_level(package)
}

/// Define o nível de um pacote (`br_commons.cache` ou `br_commons::cache`).
pub fn set_package_level(package: &str, level: LogLevel) {
    state().filter.set_package_level(package, level);
    refresh_debug_sink();
}

/// Remove o nível de um pacote.
pub fn remove_package_level(package: &str) {
    state().filter.remove_package_level(package);
    refresh_debug_sink();
}

/// Remove todos os níveis por pacote.
pub fn clear_package_filters() {
    state().filter.clear_package_filters();
    refresh_debug_sink();
}

/// Os canais atuais.
pub fn channels() -> Vec<Arc<dyn LogChannel>> {
    state()
        .channels
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// Troca todos os canais por `channel`.
pub fn set_channel(channel: impl LogChannel + 'static) {
    *state()
        .channels
        .write()
        .unwrap_or_else(PoisonError::into_inner) = vec![Arc::new(channel)];
}

/// Acrescenta um canal.
pub fn add_channel(channel: impl LogChannel + 'static) {
    state()
        .channels
        .write()
        .unwrap_or_else(PoisonError::into_inner)
        .push(Arc::new(channel));
}

/// Se uma mensagem de `level` sairia de `class`: o nível efetivo da classe é a única autoridade.
pub fn enabled_for(level: LogLevel, class: &str) -> bool {
    let filter = &state().filter;
    if class.is_empty() || !filter.has_package_filters() {
        return level.reaches(filter.level());
    }
    level.reaches(filter.effective_level(class))
}

/// Se uma mensagem de `level` pode sair de alguma classe: o nível global ou algum pacote a deixa passar.
///
/// Para quem precisa decidir antes de montar um argumento caro (o portão de dentro do macro chega depois dele).
pub fn enabled(level: LogLevel) -> bool {
    let filter = &state().filter;
    level.reaches(filter.level()) || filter.any_package_reaches(level)
}

/// Emite sem consultar o portão; os macros consultam antes. `FATAL` leva a origem na mensagem.
pub fn emit(level: LogLevel, class: &str, frame: StackFrame, message: &dyn Fn() -> String) {
    let _ = class;
    let state = state();
    let channels = channels();
    if level == LogLevel::Fatal {
        let with_origin = || format!("{}\n  {frame}", message());
        state.forwarder.forward(
            &LogRecord::full(
                time::millis(),
                level,
                crate::threads::name(),
                &with_origin,
                Some(frame),
            ),
            &channels,
        );
    } else {
        state.forwarder.forward(
            &LogRecord::full(
                time::millis(),
                level,
                crate::threads::name(),
                message,
                Some(frame),
            ),
            &channels,
        );
    }
}

/// Passa pelo portão e emite: `log!(LogLevel::Info, "x = {}", x)`.
#[macro_export]
macro_rules! log {
    ($level:expr, $($arg:tt)+) => {{
        let level = $level;
        if $crate::logger::enabled_for(level, module_path!()) {
            $crate::logger::emit(
                level,
                module_path!(),
                $crate::meta::StackFrame { file: file!(), line: line!(), column: column!() },
                &|| format!($($arg)+),
            );
        }
    }};
}

/// Log em `VERBOSE`.
#[macro_export]
macro_rules! verbose { ($($arg:tt)+) => { $crate::log!($crate::logger::LogLevel::Verbose, $($arg)+) }; }
/// Log em `TRACE`.
#[macro_export]
macro_rules! trace { ($($arg:tt)+) => { $crate::log!($crate::logger::LogLevel::Trace, $($arg)+) }; }
/// Log em `DEBUG`.
#[macro_export]
macro_rules! debug { ($($arg:tt)+) => { $crate::log!($crate::logger::LogLevel::Debug, $($arg)+) }; }
/// Log em `INFO`.
#[macro_export]
macro_rules! info { ($($arg:tt)+) => { $crate::log!($crate::logger::LogLevel::Info, $($arg)+) }; }
/// Log em `WARN`.
#[macro_export]
macro_rules! warn { ($($arg:tt)+) => { $crate::log!($crate::logger::LogLevel::Warn, $($arg)+) }; }
/// Log em `ERROR`.
#[macro_export]
macro_rules! error { ($($arg:tt)+) => { $crate::log!($crate::logger::LogLevel::Error, $($arg)+) }; }
/// Log em `FATAL`.
#[macro_export]
macro_rules! fatal { ($($arg:tt)+) => { $crate::log!($crate::logger::LogLevel::Fatal, $($arg)+) }; }

/// Instala um `panic hook` que registra o pânico em `FATAL` e chama o anterior (a ponte que sobra do `bridge` JUL).
pub fn log_panics() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let frame = info.location().map_or(
            StackFrame {
                file: "?",
                line: 0,
                column: 0,
            },
            |location| StackFrame {
                file: "panic",
                line: location.line(),
                column: location.column(),
            },
        );
        let origin = info.location().map(ToString::to_string).unwrap_or_default();
        if enabled_for(LogLevel::Fatal, "panic") {
            emit(LogLevel::Fatal, "panic", frame, &|| {
                format!("{info} ({origin})")
            });
        }
        previous(info);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing;
    use std::sync::Mutex;

    const CACHE_CLASS: &str = "br.commons.cache.Cache";
    const CACHE_PKG: &str = "br.commons.cache";
    const ALPHA: &str = "br_commons.logger.tests.alpha";

    mod alpha {
        pub fn debug(text: &str) {
            crate::debug!("{text}");
        }
        pub fn info(text: &str) {
            crate::info!("{text}");
        }
        pub fn warn(text: &str) {
            crate::warn!("{text}");
        }
    }

    mod beta {
        pub fn debug(text: &str) {
            crate::debug!("{text}");
        }
        pub fn info(text: &str) {
            crate::info!("{text}");
        }
    }

    /// Serializa (estado global), zera a configuração e devolve as linhas capturadas.
    fn setup() -> (std::sync::MutexGuard<'static, ()>, Arc<Mutex<Vec<String>>>) {
        let guard = testing::lock();
        clear_package_filters();
        set_level(LogLevel::Info);
        let captured = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&captured);
        set_channel(move |line: &str| sink.lock().unwrap().push(line.to_owned()));
        (guard, captured)
    }

    fn seen(captured: &Mutex<Vec<String>>, marker: &str) -> bool {
        captured
            .lock()
            .unwrap()
            .iter()
            .any(|line| line.contains(marker))
    }

    fn teardown() {
        clear_package_filters();
        set_level(LogLevel::Info);
        set_channel(ConsoleChannel);
    }

    #[test]
    fn gate_follows_the_global_level_without_package_filter() {
        let _guard = setup();
        assert!(!enabled_for(LogLevel::Debug, CACHE_CLASS));
        assert!(enabled_for(LogLevel::Warn, CACHE_CLASS));
        set_level(LogLevel::Debug);
        assert!(enabled_for(LogLevel::Debug, CACHE_CLASS));
        teardown();
    }

    #[test]
    fn package_override_wins_over_root() {
        let _guard = setup();
        set_level(LogLevel::Warn);
        set_package_level(CACHE_PKG, LogLevel::Debug);
        assert!(enabled_for(LogLevel::Debug, CACHE_CLASS));
        assert!(!enabled_for(
            LogLevel::Debug,
            "br.commons.platform.NativeCache"
        ));
        teardown();
    }

    #[test]
    fn package_override_can_be_more_restrictive() {
        let _guard = setup();
        set_level(LogLevel::Debug);
        set_package_level(CACHE_PKG, LogLevel::Warn);
        assert!(!enabled_for(LogLevel::Debug, CACHE_CLASS));
        assert!(enabled_for(LogLevel::Warn, CACHE_CLASS));
        teardown();
    }

    #[test]
    fn off_silences_everything() {
        let _guard = setup();
        set_level(LogLevel::Off);
        assert!(!enabled_for(LogLevel::Fatal, CACHE_CLASS));
        assert!(!enabled_for(LogLevel::Debug, CACHE_CLASS));
        assert!(!enabled(LogLevel::Fatal));
        teardown();
    }

    #[test]
    fn enabled_without_a_class_is_true_if_any_package_could_emit() {
        let _guard = setup();
        assert!(!enabled(LogLevel::Debug));
        set_package_level(CACHE_PKG, LogLevel::Debug);
        assert!(enabled(LogLevel::Debug));
        teardown();
    }

    #[test]
    fn package_more_verbose_than_root_emits() {
        let (_guard, captured) = setup();
        set_level(LogLevel::Warn);
        set_package_level(ALPHA, LogLevel::Debug);
        alpha::debug("alpha-debug");
        beta::debug("beta-debug");
        assert!(seen(&captured, "alpha-debug"));
        assert!(!seen(&captured, "beta-debug"));
        teardown();
    }

    #[test]
    fn package_more_restrictive_than_root_suppresses() {
        let (_guard, captured) = setup();
        set_level(LogLevel::Debug);
        set_package_level(ALPHA, LogLevel::Warn);
        alpha::debug("alpha-debug");
        alpha::warn("alpha-warn");
        beta::debug("beta-debug");
        assert!(!seen(&captured, "alpha-debug"));
        assert!(seen(&captured, "alpha-warn"));
        assert!(seen(&captured, "beta-debug"));
        teardown();
    }

    #[test]
    fn root_off_silences_everything_but_a_package_can_reenable() {
        let (_guard, captured) = setup();
        set_level(LogLevel::Off);
        beta::info("beta-info");
        assert!(!seen(&captured, "beta-info"));
        set_package_level(ALPHA, LogLevel::Info);
        alpha::info("alpha-info");
        assert!(seen(&captured, "alpha-info"));
        teardown();
    }

    /// Texto de terceiros com `%` ou `{}` nunca é formato.
    #[test]
    fn third_party_text_is_never_a_format_string() {
        let (_guard, captured) = setup();
        let foreign = "Loopback interface: 0:0:0:0:0:0:0:1%lo {x}";
        crate::info!("{foreign}");
        assert!(seen(&captured, foreign));
        teardown();
    }

    #[test]
    fn fatal_carries_its_origin_and_the_message_is_lazy() {
        let (_guard, captured) = setup();
        set_level(LogLevel::Error);
        let evaluated = std::cell::Cell::new(false);
        crate::info!("{}", {
            evaluated.set(true);
            "x"
        });
        assert!(
            !evaluated.get(),
            "abaixo do nível, a mensagem não é calculada"
        );
        crate::fatal!("boom");
        let lines = captured.lock().unwrap().clone();
        assert!(lines[0].contains("boom\n  at "), "{lines:?}");
        teardown();
    }

    #[test]
    fn debug_timing_follows_the_debug_level() {
        let (_guard, captured) = setup();
        debug::nanos(|| 1);
        assert!(!seen(&captured, " time: "));
        set_level(LogLevel::Debug);
        assert_eq!(debug::millis(|| 7), 7);
        assert!(seen(&captured, " time: "), "{:?}", captured.lock().unwrap());
        set_level(LogLevel::Info);
        let before = captured.lock().unwrap().len();
        debug::nanos(|| 1);
        assert_eq!(captured.lock().unwrap().len(), before);
        teardown();
    }

    #[test]
    fn environment_configuration() {
        let filter = LogFilter::new(LogLevel::Info);
        configure(
            &filter,
            Some("warn"),
            Some("a.b=debug, c = trace,,bad,x=nope"),
        );
        assert_eq!(filter.level(), LogLevel::Warn);
        assert_eq!(filter.effective_level("a.b.C"), LogLevel::Debug);
        assert_eq!(filter.effective_level("c"), LogLevel::Trace);
        assert_eq!(filter.effective_level("x"), LogLevel::Warn);

        let untouched = LogFilter::new(LogLevel::Info);
        configure(&untouched, Some("nope"), None);
        assert_eq!(untouched.level(), LogLevel::Info);
    }
}
