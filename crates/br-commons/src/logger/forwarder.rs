//! Formatação e entrega (`br.commons.logger.LogForwarder` e `forwarder.*`).
//!
//! No Java, uma cadeia selada de sete classes (uma por nível) acabava em um único `VerboseForwarder`, que
//! emitia todos os níveis; quem decide emitir é o portão do `Logger`. Aqui é um único método.

use super::channel::LogChannel;
use super::level::{LogLevel, RESET};
use super::mdc;
use super::record::LogRecord;
use crate::chrono::{DateTime, zone};
use std::sync::Arc;

/// Formata um registro e o entrega aos canais.
pub trait LogForwarder: Send + Sync {
    /// Emite `record` em todos os `channels`.
    fn forward(&self, record: &LogRecord, channels: &[Arc<dyn LogChannel>]);
}

/// A linha padrão: `2026-09-30 12:00:00,123 INFO    [thread] arquivo:linha [mdc] mensagem`, com cores.
#[derive(Debug, Default, Clone, Copy)]
pub struct LineForwarder;

impl LogForwarder for LineForwarder {
    fn forward(&self, record: &LogRecord, channels: &[Arc<dyn LogChannel>]) {
        let line = format_line(record);
        for channel in channels {
            channel.write(&line);
        }
    }
}

/// `yyyy-MM-dd HH:mm:ss,SSS` no fuso local.
pub fn format_timestamp(millis: i64) -> String {
    let seconds = millis.div_euclid(1000);
    let local = DateTime::from_epoch_seconds(
        seconds + i64::from(zone::offset_at(seconds)),
        (millis.rem_euclid(1000) * 1_000_000) as u32,
    );
    format!(
        "{} {:02}:{:02}:{:02},{:03}",
        local.date(),
        local.hour(),
        local.minute(),
        local.second(),
        local.nanos() / 1_000_000
    )
}

/// A linha de `record`.
pub fn format_line(record: &LogRecord) -> String {
    let level: LogLevel = record.level;
    let color = level.color();
    let origin = record
        .caller
        .map(|frame| format!("{}:{}", frame.file, frame.line))
        .unwrap_or_default();
    format!(
        "{} {}{RESET} [{color}{}{RESET}] {color}{origin}{RESET} {} {}",
        format_timestamp(record.timestamp),
        level.colored(),
        record.thread_name,
        mdc::prefix(),
        record.user_message()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamp_has_millis_and_shape() {
        let stamp = format_timestamp(1_234);
        assert_eq!(stamp.len(), "1970-01-01 00:00:01,234".len());
        assert!(stamp.ends_with(",234"), "{stamp}");
    }

    #[test]
    fn line_carries_level_thread_origin_context_and_message() {
        mdc::push("req", "7");
        let frame = crate::meta::caller();
        let record = LogRecord::full(
            0,
            LogLevel::Warn,
            "worker".to_owned(),
            &|| "algo".to_owned(),
            Some(frame),
        );
        let line = format_line(&record);
        assert!(line.contains("WARN"), "{line}");
        assert!(line.contains("[\u{1b}[1;33mworker"), "{line}");
        assert!(line.contains("forwarder.rs:"), "{line}");
        assert!(line.ends_with("[req=7] algo"), "{line}");
    }
}
