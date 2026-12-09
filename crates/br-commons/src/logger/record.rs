//! Um registro de log (`br.commons.logger.LogRecord`).

use super::level::LogLevel;
use crate::meta::StackFrame;

/// Um registro de log: quando, nível, thread, mensagem preguiçosa e a origem, se conhecida.
pub struct LogRecord<'a> {
    /// Milissegundos desde 1970-01-01T00:00Z.
    pub timestamp: i64,
    /// Nível.
    pub level: LogLevel,
    /// Nome da thread que logou.
    pub thread_name: String,
    message: &'a dyn Fn() -> String,
    /// Origem da chamada.
    pub caller: Option<StackFrame>,
}

impl<'a> LogRecord<'a> {
    /// Registro da thread atual, sem origem.
    pub fn new(timestamp: i64, level: LogLevel, message: &'a dyn Fn() -> String) -> Self {
        Self::full(timestamp, level, crate::threads::name(), message, None)
    }

    /// Registro com todos os campos.
    pub fn full(
        timestamp: i64,
        level: LogLevel,
        thread_name: String,
        message: &'a dyn Fn() -> String,
        caller: Option<StackFrame>,
    ) -> Self {
        Self {
            timestamp,
            level,
            thread_name,
            message,
            caller,
        }
    }

    /// A mensagem do usuário; calculada a cada chamada.
    pub fn user_message(&self) -> String {
        (self.message)()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn new_stores_the_fields() {
        let record = LogRecord::new(42, LogLevel::Info, &|| "hello".to_owned());
        assert_eq!(record.timestamp, 42);
        assert_eq!(record.level, LogLevel::Info);
        assert_eq!(record.thread_name, crate::threads::name());
        assert!(record.caller.is_none());
    }

    #[test]
    fn user_message_comes_from_the_supplier() {
        let record = LogRecord::new(0, LogLevel::Debug, &|| "test message".to_owned());
        assert_eq!(record.user_message(), "test message");
    }

    #[test]
    fn full_sets_the_caller() {
        let frame = crate::meta::caller();
        let record = LogRecord::full(
            0,
            LogLevel::Warn,
            "main".to_owned(),
            &|| "msg".to_owned(),
            Some(frame),
        );
        assert_eq!(record.thread_name, "main");
        assert_eq!(record.caller, Some(frame));
        assert_eq!(record.level, LogLevel::Warn);
    }

    #[test]
    fn the_message_is_lazy() {
        let calls = Cell::new(0);
        let message = || {
            calls.set(calls.get() + 1);
            "msg".to_owned()
        };
        let record = LogRecord::new(0, LogLevel::Info, &message);
        assert_eq!(calls.get(), 0);
        record.user_message();
        assert_eq!(calls.get(), 1);
    }
}
