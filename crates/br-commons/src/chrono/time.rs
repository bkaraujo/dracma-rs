//! Relógio (`br.commons.chrono.Time`). `nanos()` do Java vira [`monotonic`], um [`Instant`].

use super::{Date, DateTime, zone};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

fn since_epoch() -> (i64, u32) {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(elapsed) => (elapsed.as_secs() as i64, elapsed.subsec_nanos()),
        Err(before) => (-(before.duration().as_secs() as i64), 0),
    }
}

/// Milissegundos desde 1970-01-01T00:00Z.
pub fn millis() -> i64 {
    let (seconds, nanos) = since_epoch();
    seconds * 1000 + i64::from(nanos / 1_000_000)
}

/// Segundos desde 1970-01-01T00:00Z, com fração.
pub fn seconds() -> f64 {
    let (seconds, nanos) = since_epoch();
    seconds as f64 + f64::from(nanos) * 1e-9
}

/// Instante monotônico, para medir intervalos.
pub fn monotonic() -> Instant {
    Instant::now()
}

/// Data e hora locais.
pub fn now() -> DateTime {
    let (seconds, nanos) = since_epoch();
    DateTime::from_epoch_seconds(seconds + i64::from(zone::offset_at(seconds)), nanos)
}

/// A data local.
pub fn today() -> Date {
    now().date()
}

/// A data local em `yyyy-MM-dd`.
pub fn yyyy_mm_dd() -> String {
    today().to_string()
}

/// Milissegundos desde 1970-01-01T00:00Z da meia-noite local de `date`.
pub fn millis_of(date: Date) -> i64 {
    let midnight = date.to_days() * 86_400;
    (midnight - i64::from(zone::offset_at(midnight))) * 1000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_moves_forward() {
        let before = millis();
        assert!(before > 0);
        std::thread::sleep(std::time::Duration::from_millis(1));
        assert!(millis() >= before);
        assert!(monotonic().elapsed().as_nanos() < 1_000_000_000);
    }

    #[test]
    fn seconds_roughly_match_millis() {
        assert!(seconds() > 0.0);
        assert!((seconds() - millis() as f64 / 1000.0).abs() < 1.0);
    }

    #[test]
    fn today_is_iso_and_in_the_current_year() {
        let text = yyyy_mm_dd();
        assert!(Date::parse_iso(&text).is_some(), "{text}");
        assert_eq!(today().year(), now().date().year());
        let utc_year = DateTime::from_epoch_seconds(millis() / 1000, 0)
            .date()
            .year();
        assert!((today().year() - utc_year).abs() <= 1);
    }

    #[test]
    fn local_midnight_is_within_a_day_of_utc() {
        let date = Date::new(2024, 12, 8).unwrap();
        assert!((millis_of(date) - date.to_days() * 86_400_000).abs() <= 14 * 3_600_000);
    }
}
