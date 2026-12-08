//! Fuso local, lido do TZif do sistema (`TZ`, ou `/etc/localtime`).
//!
//! Usa as transições gravadas no arquivo; a regra POSIX do rodapé (horário de verão futuro além da última
//! transição) não é aplicada, o que basta para fusos sem horário de verão, como `America/Sao_Paulo` desde 2019.
//! Sem arquivo legível (Windows, contêiner mínimo), o fuso é UTC.

use std::path::PathBuf;
use std::sync::OnceLock;

#[derive(Debug)]
struct Zone {
    transitions: Vec<i64>,
    types: Vec<u8>,
    offsets: Vec<(i32, bool)>,
}

static LOCAL: OnceLock<Option<Zone>> = OnceLock::new();

/// Deslocamento do fuso local, em segundos, no instante `utc_seconds` desde 1970-01-01T00:00Z.
pub fn offset_at(utc_seconds: i64) -> i32 {
    LOCAL
        .get_or_init(load)
        .as_ref()
        .map_or(0, |zone| zone.offset_at(utc_seconds))
}

fn load() -> Option<Zone> {
    let path = match std::env::var("TZ") {
        Ok(tz) => {
            let tz = tz.trim_start_matches(':');
            if tz.is_empty() || tz == "UTC" || tz == "Etc/UTC" {
                return None;
            }
            if tz.starts_with('/') {
                PathBuf::from(tz)
            } else {
                PathBuf::from("/usr/share/zoneinfo").join(tz)
            }
        }
        Err(_) => PathBuf::from("/etc/localtime"),
    };
    parse(&std::fs::read(path).ok()?)
}

fn u32_at(bytes: &[u8], at: usize) -> Option<usize> {
    let slice = bytes.get(at..at + 4)?;
    Some(u32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]]) as usize)
}

/// Contagens do cabeçalho: (isutcnt, isstdcnt, leapcnt, timecnt, typecnt, charcnt).
fn header(bytes: &[u8], at: usize) -> Option<[usize; 6]> {
    if bytes.get(at..at + 4)? != b"TZif" {
        return None;
    }
    let mut counts = [0; 6];
    for (index, count) in counts.iter_mut().enumerate() {
        *count = u32_at(bytes, at + 20 + index * 4)?;
    }
    Some(counts)
}

fn parse(bytes: &[u8]) -> Option<Zone> {
    let [isut, isstd, leap, times, types, chars] = header(bytes, 0)?;
    let version = *bytes.get(4)?;
    if version >= b'2' {
        let second = 44 + times * 5 + types * 6 + chars + leap * 8 + isstd + isut;
        let [_, _, _, times, types, _] = header(bytes, second)?;
        block(bytes, second + 44, times, types, 8)
    } else {
        block(bytes, 44, times, types, 4)
    }
}

fn block(bytes: &[u8], at: usize, times: usize, types: usize, size: usize) -> Option<Zone> {
    let mut transitions = Vec::with_capacity(times);
    for index in 0..times {
        let slice = bytes.get(at + index * size..at + (index + 1) * size)?;
        let value = if size == 8 {
            i64::from_be_bytes(slice.try_into().ok()?)
        } else {
            i64::from(i32::from_be_bytes(slice.try_into().ok()?))
        };
        transitions.push(value);
    }
    let indexes = at + times * size;
    let kinds = bytes.get(indexes..indexes + times)?.to_vec();
    let infos = indexes + times;
    let mut offsets = Vec::with_capacity(types);
    for index in 0..types {
        let info = bytes.get(infos + index * 6..infos + index * 6 + 6)?;
        offsets.push((
            i32::from_be_bytes([info[0], info[1], info[2], info[3]]),
            info[4] != 0,
        ));
    }
    if offsets.is_empty() {
        return None;
    }
    Some(Zone {
        transitions,
        types: kinds,
        offsets,
    })
}

impl Zone {
    fn offset_at(&self, utc_seconds: i64) -> i32 {
        let passed = self.transitions.partition_point(|&t| t <= utc_seconds);
        let kind = match passed {
            0 => self.offsets.iter().position(|&(_, dst)| !dst).unwrap_or(0),
            n => self.types.get(n - 1).map_or(0, |&k| usize::from(k)),
        };
        self.offsets.get(kind).map_or(0, |&(offset, _)| offset)
    }
}

#[cfg(test)]
mod tests {
    use super::parse;

    /// TZif v1 mínimo: uma transição em `at` de -02:00 (verão) para -03:00.
    fn tzif(at: i32) -> Vec<u8> {
        let mut bytes = b"TZif".to_vec();
        bytes.extend([0; 16]);
        for count in [0u32, 0, 0, 1, 2, 4] {
            bytes.extend(count.to_be_bytes());
        }
        bytes.extend(at.to_be_bytes());
        bytes.push(1);
        bytes.extend((-7200i32).to_be_bytes());
        bytes.extend([1, 0]);
        bytes.extend((-10800i32).to_be_bytes());
        bytes.extend([0, 0]);
        bytes.extend(b"-02\0");
        bytes
    }

    #[test]
    fn offsets_follow_the_transitions() {
        let zone = parse(&tzif(1_000)).unwrap();
        assert_eq!(zone.offset_at(999), -10_800);
        assert_eq!(zone.offset_at(1_000), -10_800);
        assert_eq!(zone.offset_at(2_000_000_000), -10_800);
        assert!(parse(b"nope").is_none());
    }

    #[test]
    fn the_system_zone_is_readable_when_present() {
        let offset = super::offset_at(1_733_666_400);
        assert!((-14 * 3600..=14 * 3600).contains(&offset));
    }
}
