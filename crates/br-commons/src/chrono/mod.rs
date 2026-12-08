//! Calendário civil próprio (`br.commons.chrono` + o que o Java pegava de `java.time`).
//!
//! [`Date`], [`YearMonth`] e [`DateTime`] no calendário gregoriano proléptico; [`time`] lê o relógio, no fuso
//! local de [`zone`].

pub mod time;
pub mod zone;

use std::collections::HashMap;
use std::fmt;
use std::sync::LazyLock;

/// Milissegundos em um dia.
pub const MILLIS_IN_DAY: i64 = 86_400_000;

/// Meses em português, em maiúsculas, para o número do mês.
pub static MONTHS_PT_BR: LazyLock<HashMap<&'static str, u8>> = LazyLock::new(|| {
    months([
        "JANEIRO",
        "FEVEREIRO",
        "MARÇO",
        "ABRIL",
        "MAIO",
        "JUNHO",
        "JULHO",
        "AGOSTO",
        "SETEMBRO",
        "OUTUBRO",
        "NOVEMBRO",
        "DEZEMBRO",
    ])
});

/// Meses em inglês, em maiúsculas, para o número do mês.
pub static MONTHS_EN_US: LazyLock<HashMap<&'static str, u8>> = LazyLock::new(|| {
    months([
        "JANUARY",
        "FEBRUARY",
        "MARCH",
        "APRIL",
        "MAY",
        "JUNE",
        "JULY",
        "AUGUST",
        "SEPTEMBER",
        "OCTOBER",
        "NOVEMBER",
        "DECEMBER",
    ])
});

fn months(names: [&'static str; 12]) -> HashMap<&'static str, u8> {
    names.into_iter().zip(1..).collect()
}

/// Se `year` é bissexto.
pub fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Dias de `month` em `year`; zero para mês fora de 1..=12.
pub fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// Data civil.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}

impl Date {
    /// A data, se existir no calendário.
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        (day >= 1 && day <= days_in_month(year, month)).then_some(Self { year, month, day })
    }

    /// O ano.
    pub fn year(self) -> i32 {
        self.year
    }

    /// O mês, 1..=12.
    pub fn month(self) -> u8 {
        self.month
    }

    /// O dia do mês.
    pub fn day(self) -> u8 {
        self.day
    }

    /// O mês da data.
    pub fn year_month(self) -> YearMonth {
        YearMonth {
            year: self.year,
            month: self.month,
        }
    }

    /// Dias desde 1970-01-01.
    pub fn to_days(self) -> i64 {
        let month = i64::from(self.month);
        let year = i64::from(self.year) - i64::from(month <= 2);
        let era = if year >= 0 { year } else { year - 399 } / 400;
        let year_of_era = year - era * 400;
        let day_of_year = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5
            + i64::from(self.day)
            - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * 146_097 + day_of_era - 719_468
    }

    /// A data `days` dias depois de 1970-01-01.
    pub fn from_days(days: i64) -> Self {
        let z = days + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let day_of_era = z - era * 146_097;
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let mp = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = year_of_era + era * 400 + i64::from(month <= 2);
        Self {
            year: year as i32,
            month: month as u8,
            day: day as u8,
        }
    }

    /// A data `days` dias depois (ou antes, se negativo).
    pub fn plus_days(self, days: i64) -> Self {
        Self::from_days(self.to_days() + days)
    }

    /// Dia da semana, 1 (segunda) a 7 (domingo).
    pub fn day_of_week(self) -> u8 {
        ((self.to_days() + 3).rem_euclid(7) + 1) as u8
    }

    /// A data de `dd/MM/yyyy`.
    pub fn parse_ddmmyyyy(text: &str) -> Option<Self> {
        let bytes = text.as_bytes();
        if bytes.len() != 10 || bytes[2] != b'/' || bytes[5] != b'/' {
            return None;
        }
        Self::new(
            number(&text[6..10])?,
            number(&text[3..5])?,
            number(&text[0..2])?,
        )
    }

    /// A data de `yyyy-MM-dd`.
    pub fn parse_iso(text: &str) -> Option<Self> {
        let bytes = text.as_bytes();
        if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return None;
        }
        Self::new(
            number(&text[0..4])?,
            number(&text[5..7])?,
            number(&text[8..10])?,
        )
    }

    /// `dd/MM/yyyy`.
    pub fn format_ddmmyyyy(self) -> String {
        format!("{:02}/{:02}/{:04}", self.day, self.month, self.year)
    }
}

/// `yyyy-MM-dd`.
impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

fn number<T: std::str::FromStr>(text: &str) -> Option<T> {
    if text.bytes().all(|b| b.is_ascii_digit()) {
        text.parse().ok()
    } else {
        None
    }
}

/// O primeiro `dd/MM/yyyy` (só a forma, sem validar a data) em `text`.
pub fn find_ddmmyyyy(text: &str) -> Option<&str> {
    let bytes = text.as_bytes();
    let digit = |i: usize| bytes[i].is_ascii_digit();
    (0..bytes.len().saturating_sub(9))
        .find(|&i| {
            digit(i)
                && digit(i + 1)
                && bytes[i + 2] == b'/'
                && digit(i + 3)
                && digit(i + 4)
                && bytes[i + 5] == b'/'
                && (i + 6..i + 10).all(digit)
        })
        .map(|i| &text[i..i + 10])
}

/// Mês de um ano.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct YearMonth {
    year: i32,
    month: u8,
}

impl YearMonth {
    /// O mês, se `month` estiver em 1..=12.
    pub fn new(year: i32, month: u8) -> Option<Self> {
        (1..=12).contains(&month).then_some(Self { year, month })
    }

    /// O ano.
    pub fn year(self) -> i32 {
        self.year
    }

    /// O mês, 1..=12.
    pub fn month(self) -> u8 {
        self.month
    }

    /// O mês `months` meses depois (ou antes, se negativo).
    pub fn plus_months(self, months: i32) -> Self {
        let index = i64::from(self.year) * 12 + i64::from(self.month) - 1 + i64::from(months);
        Self {
            year: index.div_euclid(12) as i32,
            month: (index.rem_euclid(12) + 1) as u8,
        }
    }

    /// Dias do mês.
    pub fn length(self) -> u8 {
        days_in_month(self.year, self.month)
    }

    /// O primeiro dia.
    pub fn first_day(self) -> Date {
        Date {
            year: self.year,
            month: self.month,
            day: 1,
        }
    }

    /// O último dia.
    pub fn last_day(self) -> Date {
        Date {
            year: self.year,
            month: self.month,
            day: self.length(),
        }
    }

    /// O dia `day` do mês, limitado ao último (dia 31 em fevereiro é o 28 ou 29).
    pub fn day_or_last(self, day: u8) -> Date {
        Date {
            year: self.year,
            month: self.month,
            day: day.clamp(1, self.length()),
        }
    }

    /// O mês de `yyyy-MM`.
    pub fn parse(text: &str) -> Option<Self> {
        let bytes = text.as_bytes();
        if bytes.len() != 7 || bytes[4] != b'-' {
            return None;
        }
        Self::new(number(&text[0..4])?, number(&text[5..7])?)
    }
}

/// `yyyy-MM`.
impl fmt::Display for YearMonth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}", self.year, self.month)
    }
}

/// Data e hora civis, sem fuso.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DateTime {
    date: Date,
    seconds_of_day: u32,
    nanos: u32,
}

impl DateTime {
    /// A data e hora, se a hora existir.
    pub fn new(date: Date, hour: u8, minute: u8, second: u8, nanos: u32) -> Option<Self> {
        (hour < 24 && minute < 60 && second < 60 && nanos < 1_000_000_000).then_some(Self {
            date,
            seconds_of_day: u32::from(hour) * 3600 + u32::from(minute) * 60 + u32::from(second),
            nanos,
        })
    }

    /// A data e hora de `seconds` segundos desde 1970-01-01T00:00 (mais `nanos`).
    pub fn from_epoch_seconds(seconds: i64, nanos: u32) -> Self {
        Self {
            date: Date::from_days(seconds.div_euclid(86_400)),
            seconds_of_day: seconds.rem_euclid(86_400) as u32,
            nanos: nanos % 1_000_000_000,
        }
    }

    /// Segundos desde 1970-01-01T00:00.
    pub fn epoch_seconds(self) -> i64 {
        self.date.to_days() * 86_400 + i64::from(self.seconds_of_day)
    }

    /// A data.
    pub fn date(self) -> Date {
        self.date
    }

    /// A hora, 0..=23.
    pub fn hour(self) -> u8 {
        (self.seconds_of_day / 3600) as u8
    }

    /// O minuto.
    pub fn minute(self) -> u8 {
        (self.seconds_of_day / 60 % 60) as u8
    }

    /// O segundo.
    pub fn second(self) -> u8 {
        (self.seconds_of_day % 60) as u8
    }

    /// Os nanossegundos do segundo.
    pub fn nanos(self) -> u32 {
        self.nanos
    }
}

/// `yyyy-MM-ddTHH:mm:ss`.
impl fmt::Display for DateTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}T{:02}:{:02}:{:02}",
            self.date,
            self.hour(),
            self.minute(),
            self.second()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn millis_in_day() {
        assert_eq!(MILLIS_IN_DAY, 86_400_000);
    }

    #[test]
    fn months_in_portuguese() {
        assert_eq!(MONTHS_PT_BR.len(), 12);
        assert_eq!(MONTHS_PT_BR.get("JANEIRO"), Some(&1));
        assert_eq!(MONTHS_PT_BR.get("MARÇO"), Some(&3));
        assert_eq!(MONTHS_PT_BR.get("JUNHO"), Some(&6));
        assert_eq!(MONTHS_PT_BR.get("DEZEMBRO"), Some(&12));
    }

    /// Regressão (C16): en-US tinha "JULLY".
    #[test]
    fn english_july_is_spelled_right() {
        assert_eq!(MONTHS_EN_US.get("JULY"), Some(&7));
        assert!(!MONTHS_EN_US.contains_key("JULLY"));
    }

    #[test]
    fn finds_ddmmyyyy() {
        assert_eq!(find_ddmmyyyy("31/12/2024"), Some("31/12/2024"));
        assert_eq!(find_ddmmyyyy("em 01/01/2000 pago"), Some("01/01/2000"));
        assert_eq!(find_ddmmyyyy("2024-12-31"), None);
        assert_eq!(find_ddmmyyyy("31-12-2024"), None);
        assert_eq!(find_ddmmyyyy("1/1/2000"), None);
    }

    #[test]
    fn parses_and_formats_ddmmyyyy() {
        let date = Date::parse_ddmmyyyy("31/12/2024").unwrap();
        assert_eq!((date.day(), date.month(), date.year()), (31, 12, 2024));
        assert_eq!(
            Date::new(2024, 3, 15).unwrap().format_ddmmyyyy(),
            "15/03/2024"
        );
        assert_eq!(Date::parse_ddmmyyyy("30/02/2024"), None);
        assert_eq!(Date::parse_ddmmyyyy("3/12/2024"), None);
        assert_eq!(
            Date::parse_iso("2024-02-29").unwrap().to_string(),
            "2024-02-29"
        );
        assert_eq!(Date::parse_iso("2023-02-29"), None);
    }

    #[test]
    fn days_round_trip_over_the_calendar() {
        assert_eq!(Date::new(1970, 1, 1).unwrap().to_days(), 0);
        assert_eq!(Date::new(2000, 3, 1).unwrap().to_days(), 11_017);
        assert_eq!(Date::from_days(-1), Date::new(1969, 12, 31).unwrap());
        for days in (-800_000..800_000).step_by(37) {
            assert_eq!(Date::from_days(days).to_days(), days);
        }
        assert_eq!(
            Date::new(2024, 12, 31).unwrap().plus_days(1),
            Date::new(2025, 1, 1).unwrap()
        );
        assert_eq!(Date::new(2024, 12, 8).unwrap().day_of_week(), 7);
    }

    #[test]
    fn year_months_move_and_clamp() {
        let january = YearMonth::new(2024, 1).unwrap();
        assert_eq!(january.plus_months(-1), YearMonth::new(2023, 12).unwrap());
        assert_eq!(january.plus_months(13), YearMonth::new(2025, 2).unwrap());
        assert_eq!(
            YearMonth::new(2024, 2).unwrap().last_day(),
            Date::new(2024, 2, 29).unwrap()
        );
        assert_eq!(
            YearMonth::new(2023, 2).unwrap().day_or_last(31),
            Date::new(2023, 2, 28).unwrap()
        );
        assert_eq!(YearMonth::parse("2024-07").unwrap().to_string(), "2024-07");
        assert_eq!(YearMonth::new(2024, 13), None);
    }

    #[test]
    fn date_times_from_epoch() {
        let moment = DateTime::from_epoch_seconds(1_733_666_400, 5);
        assert_eq!(moment.to_string(), "2024-12-08T14:00:00");
        assert_eq!(moment.epoch_seconds(), 1_733_666_400);
        assert_eq!(
            DateTime::from_epoch_seconds(-1, 0).to_string(),
            "1969-12-31T23:59:59"
        );
        assert_eq!(
            DateTime::new(Date::new(2024, 1, 1).unwrap(), 24, 0, 0, 0),
            None
        );
    }
}
