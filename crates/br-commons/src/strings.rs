//! Constantes e utilidades de texto (`br.commons.Strings`).
//!
//! Do Java ficaram de fora o que a `std` já faz (`isAscii` → [`str::is_ascii`], `in` → [`slice::contains`]) e
//! `matches(Pattern, …)`: não há regex na `std`; quem precisa de um padrão escreve o varredor dele.

use crate::crypto;
use std::cell::Cell;
use std::collections::hash_map::RandomState;
use std::fmt::{self, Display};
use std::hash::{BuildHasher, Hasher};
use std::io::Read;
use std::path::Path;
use std::str::FromStr;
use std::time::{SystemTime, UNIX_EPOCH};

/// `.`
pub const DOT: &str = ".";
/// Texto vazio.
pub const EMPTY: &str = "";
/// Quebra de linha da plataforma.
#[cfg(windows)]
pub const LINE_SEPARATOR: &str = "\r\n";
/// Quebra de linha da plataforma.
#[cfg(not(windows))]
pub const LINE_SEPARATOR: &str = "\n";
/// Duas quebras de linha da plataforma.
#[cfg(windows)]
pub const PARAGRAPH_SEPARATOR: &str = "\r\n\r\n";
/// Duas quebras de linha da plataforma.
#[cfg(not(windows))]
pub const PARAGRAPH_SEPARATOR: &str = "\n\n";

/// Se `text` só tem espaços (`Strings.isEmpty` no Java).
pub fn is_blank(text: &str) -> bool {
    text.trim().is_empty()
}

/// Se `text` só tem dígitos ASCII; `false` para o vazio, que não tem caractere a qualificar.
pub fn is_numeric(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_ascii_digit())
}

/// Se todo caractere de `text` é maiúsculo; `false` para o vazio.
pub fn is_upper_case(text: &str) -> bool {
    !text.is_empty() && text.chars().all(char::is_uppercase)
}

/// Se todo caractere de `text` é minúsculo; `false` para o vazio.
pub fn is_lower_case(text: &str) -> bool {
    !text.is_empty() && text.chars().all(char::is_lowercase)
}

/// Preenche a esquerda de `text` com `filler` até `size` caracteres; texto maior fica com os primeiros `size`.
pub fn lpad(text: impl Display, size: usize, filler: char) -> String {
    let text = text.to_string();
    let length = text.chars().count();
    if length >= size {
        return text.chars().take(size).collect();
    }
    let mut padded: String = std::iter::repeat_n(filler, size - length).collect();
    padded.push_str(&text);
    padded
}

/// Preenche a direita de `text` com `filler` até `size` caracteres; texto maior fica com os primeiros `size`.
pub fn rpad(text: impl Display, size: usize, filler: char) -> String {
    let text = text.to_string();
    let length = text.chars().count();
    if length >= size {
        return text.chars().take(size).collect();
    }
    let mut padded = text;
    padded.extend(std::iter::repeat_n(filler, size - length));
    padded
}

/// Só os dígitos ASCII de `text`.
pub fn only_numeric(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

/// Codificação de um texto lido de bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Charset {
    /// UTF-8; bytes inválidos são falha.
    Utf8,
    /// ISO-8859-1: cada byte é um caractere.
    Iso88591,
}

/// O texto de `bytes` em `charset`; vazio se não for UTF-8 válido.
pub fn decode(bytes: &[u8], charset: Charset) -> String {
    match charset {
        Charset::Utf8 => String::from_utf8(bytes.to_vec()).unwrap_or_default(),
        Charset::Iso88591 => bytes.iter().map(|&b| char::from(b)).collect(),
    }
}

/// O texto de `bytes`: UTF-8, ou ISO-8859-1 quando não é UTF-8 válido.
pub fn read_bytes(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => decode(bytes, Charset::Iso88591),
    }
}

/// O texto do arquivo em `path` (UTF-8 ou ISO-8859-1); vazio se não puder ser lido.
pub fn read_path(path: impl AsRef<Path>) -> String {
    std::fs::read(path)
        .map(|bytes| read_bytes(&bytes))
        .unwrap_or_default()
}

/// O texto do arquivo em `path` em `charset`; vazio se não puder ser lido ou decodificado.
pub fn read_path_with(path: impl AsRef<Path>, charset: Charset) -> String {
    std::fs::read(path)
        .map(|bytes| decode(&bytes, charset))
        .unwrap_or_default()
}

/// O texto de `stream` inteiro (UTF-8 ou ISO-8859-1); vazio se a leitura falhar.
pub fn read_stream(mut stream: impl Read) -> String {
    let mut bytes = Vec::new();
    match stream.read_to_end(&mut bytes) {
        Ok(_) => read_bytes(&bytes),
        Err(_) => String::new(),
    }
}

/// Se `text` contém algum de `terms`.
pub fn contains_any<S: AsRef<str>>(text: &str, terms: &[S]) -> bool {
    terms.iter().any(|term| text.contains(term.as_ref()))
}

/// Quantas vezes `token` aparece em `text`.
pub fn count(text: &str, token: char) -> usize {
    text.chars().filter(|&c| c == token).count()
}

/// `[1.0, 2.5]`; vazio para nenhum valor.
pub fn format_floats(values: &[f32]) -> String {
    if values.is_empty() {
        return String::new();
    }
    let items = values
        .iter()
        .map(|v| format!("{v:?}"))
        .collect::<Vec<_>>()
        .join(", ");
    format!("[{items}]")
}

/// `text` em pedaços de `chunk` caracteres (o último pode ser menor); `chunk` zero vale um.
pub fn split(text: &str, chunk: usize) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    chars
        .chunks(chunk.max(1))
        .map(|part| part.iter().collect())
        .collect()
}

/// O SHA-256 de `text` (UTF-8) em hexadecimal minúsculo.
pub fn sha256(text: &str) -> String {
    crypto::hex(&crypto::sha256(text.as_bytes()))
}

/// Falha ao ler uma lista de números separados por vírgula.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListError {
    /// Texto ausente ou vazio: não há o que responder, e um valor inventado seria pior.
    Empty,
    /// Um item que não é número.
    Invalid(String),
}

impl Display for ListError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ListError::Empty => f.write_str("Texto nulo ou vazio passado para lista de números"),
            ListError::Invalid(token) => write!(f, "Número inválido na lista: '{token}'"),
        }
    }
}

impl std::error::Error for ListError {}

/// Os números de `text` separados por vírgula (`1, 2,3`); `Strings.bytes/ints/doubles…` no Java.
pub fn list<T: FromStr>(text: Option<&str>) -> Result<Vec<T>, ListError> {
    let text = text.filter(|t| !t.is_empty()).ok_or(ListError::Empty)?;
    text.split(',')
        .map(|token| {
            token
                .trim()
                .parse()
                .map_err(|_| ListError::Invalid(token.to_owned()))
        })
        .collect()
}

/// `value` em maiúsculas, independente de idioma; vazio se só tiver espaços.
pub fn upper(value: impl Display) -> String {
    let text = value.to_string();
    if is_blank(&text) {
        String::new()
    } else {
        text.to_uppercase()
    }
}

/// `value` em minúsculas, independente de idioma; vazio se só tiver espaços.
pub fn lower(value: impl Display) -> String {
    let text = value.to_string();
    if is_blank(&text) {
        String::new()
    } else {
        text.to_lowercase()
    }
}

/// `text`, ou vazio quando ausente.
pub fn or_empty(text: Option<&str>) -> &str {
    text.unwrap_or(EMPTY)
}

/// O texto de `value`, ou `fallback` quando ausente.
pub fn or<T: Display>(value: Option<T>, fallback: &str) -> String {
    value.map_or_else(|| fallback.to_owned(), |v| v.to_string())
}

/// Junta `part` a `buffer` separado por um espaço; partes vazias são ignoradas.
pub fn append_token(buffer: &mut String, part: &str) {
    if part.is_empty() {
        return;
    }
    if !buffer.is_empty() {
        buffer.push(' ');
    }
    buffer.push_str(part);
}

thread_local! {
    static SEED: Cell<u64> = Cell::new(seed());
}

fn seed() -> u64 {
    let mut hasher = RandomState::new().build_hasher();
    hasher.write_u128(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos()),
    );
    hasher.write(format!("{:?}", std::thread::current().id()).as_bytes());
    hasher.finish()
}

/// SplitMix64: rápido e sem disputa entre threads.
fn next_random() -> u64 {
    SEED.with(|state| {
        let value = state.get().wrapping_add(0x9e37_79b9_7f4a_7c15);
        state.set(value);
        let mut z = value;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    })
}

/// UUID versão 4 aleatório na forma canônica. **Não** é criptograficamente seguro: nunca use para tokens ou
/// segredos.
pub fn uuid() -> String {
    let msb = (next_random() & 0xffff_ffff_ffff_0fff) | 0x0000_0000_0000_4000;
    let lsb = (next_random() & 0x3fff_ffff_ffff_ffff) | 0x8000_0000_0000_0000;
    format!(
        "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        msb >> 32,
        (msb >> 16) & 0xffff,
        msb & 0xffff,
        lsb >> 48,
        lsb & 0xffff_ffff_ffff
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::io;

    #[test]
    fn upper_and_lower_ignore_the_locale() {
        assert_eq!(upper("hello"), "HELLO");
        assert_eq!(upper("ação"), "AÇÃO");
        assert_eq!(upper("éxito"), "ÉXITO");
        assert_eq!(upper(42), "42");
        assert_eq!(upper(EMPTY), EMPTY);
        assert_eq!(upper("   "), EMPTY);
        assert_eq!(lower("HELLO"), "hello");
        assert_eq!(lower("AÇÃO"), "ação");
        assert_eq!(lower("   "), EMPTY);
    }

    #[test]
    fn blank_is_only_spaces() {
        assert!(is_blank("   "));
        assert!(is_blank(EMPTY));
        assert!(!is_blank("hello"));
    }

    #[test]
    fn numeric_and_case_checks() {
        assert!(is_numeric("12345"));
        assert!(!is_numeric("123a"));
        assert!(!is_numeric("12.3"));
        assert!(is_upper_case("ABC"));
        assert!(!is_upper_case("Abc"));
        assert!(is_lower_case("abc"));
        assert!(!is_lower_case("Abc"));
    }

    /// Regressão (H3): o vazio não tem caractere a qualificar.
    #[test]
    fn empty_is_neither_numeric_nor_cased() {
        assert!(!is_numeric(EMPTY));
        assert!(!is_upper_case(EMPTY));
        assert!(!is_lower_case(EMPTY));
    }

    #[test]
    fn only_numeric_strips_the_rest() {
        assert_eq!(only_numeric("123-45"), "12345");
        assert_eq!(only_numeric("(999) 123-4567"), "9991234567");
        assert_eq!(only_numeric("123"), "123");
    }

    #[test]
    fn contains_any_and_count() {
        assert!(contains_any("hello world", &["world", "xyz"]));
        assert!(!contains_any("hello world", &["foo", "bar"]));
        assert_eq!(count("banana", 'a'), 3);
        assert_eq!(count("hello", 'z'), 0);
    }

    #[test]
    fn floats_are_listed() {
        assert_eq!(format_floats(&[]), EMPTY);
        assert_eq!(format_floats(&[1.0]), "[1.0]");
        assert_eq!(format_floats(&[1.0, 2.5, 3.0]), "[1.0, 2.5, 3.0]");
    }

    #[test]
    fn split_in_chunks() {
        assert_eq!(split("abcdef", 2), ["ab", "cd", "ef"]);
        assert_eq!(split("abcde", 2), ["ab", "cd", "e"]);
        assert_eq!(split("ação", 3), ["açã", "o"]);
    }

    #[test]
    fn sha256_in_hex() {
        assert_eq!(
            sha256(EMPTY),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(sha256("hello"), sha256("hello"));
        assert_ne!(sha256("hello"), sha256("world"));
        assert_eq!(sha256("test").len(), 64);
    }

    #[test]
    fn lists_of_numbers() {
        assert_eq!(list::<i8>(Some("1,2,3")), Ok(vec![1, 2, 3]));
        assert_eq!(list::<i16>(Some("1,2")), Ok(vec![1, 2]));
        assert_eq!(list::<i32>(Some("10, 20,30")), Ok(vec![10, 20, 30]));
        assert_eq!(list::<i64>(Some("100,200")), Ok(vec![100, 200]));
        assert_eq!(list::<f32>(Some("1.5,2.5")), Ok(vec![1.5, 2.5]));
        assert_eq!(list::<f64>(Some("1.5,2.5")), Ok(vec![1.5, 2.5]));
        assert_eq!(
            list::<i32>(Some("1,,2")),
            Err(ListError::Invalid(EMPTY.to_owned()))
        );
    }

    /// Regressão: respondia um zero que ninguém escreveu.
    #[test]
    fn an_empty_or_missing_list_is_a_failure() {
        assert_eq!(list::<i32>(None), Err(ListError::Empty));
        assert_eq!(list::<f64>(Some(EMPTY)), Err(ListError::Empty));
    }

    #[test]
    fn or_empty_and_or() {
        assert_eq!(or_empty(None), EMPTY);
        assert_eq!(or_empty(Some("hello")), "hello");
        assert_eq!(or(None::<i32>, "fallback"), "fallback");
        assert_eq!(or(Some(7), "fallback"), "7");
    }

    #[test]
    fn tokens_are_separated_by_a_space_and_empty_ones_skipped() {
        let mut buffer = String::new();
        append_token(&mut buffer, "a");
        append_token(&mut buffer, EMPTY);
        append_token(&mut buffer, "b");
        assert_eq!(buffer, "a b");
    }

    #[test]
    fn pad_keeps_or_truncates_text_that_already_fills() {
        assert_eq!(lpad(12u8, 2, '0'), "12");
        assert_eq!(lpad(123i16, 2, '0'), "12");
        assert_eq!(lpad(123, 3, '0'), "123");
        assert_eq!(lpad(123i64, 2, '0'), "12");
        assert_eq!(rpad(12u8, 2, '0'), "12");
        assert_eq!(rpad(123i16, 2, '0'), "12");
        assert_eq!(rpad(123, 3, '0'), "123");
        assert_eq!(rpad(123i64, 2, '0'), "12");
    }

    #[test]
    fn pad_fills_its_side() {
        assert_eq!(lpad(7, 3, '0'), "007");
        assert_eq!(lpad("ab", 5, 'x'), "xxxab");
        assert_eq!(lpad(EMPTY, 3, '-'), "---");
        assert_eq!(rpad(7, 3, '0'), "700");
        assert_eq!(rpad("ab", 5, 'x'), "abxxx");
        assert_eq!(rpad(EMPTY, 3, '-'), "---");
    }

    #[test]
    fn files_are_read_as_utf8_or_iso_8859_1() {
        let folder = std::env::temp_dir().join(format!("br-commons-strings-{}", uuid()));
        std::fs::create_dir_all(&folder).unwrap();
        let utf8 = folder.join("utf8");
        let latin = folder.join("latin");
        std::fs::write(&utf8, "ação").unwrap();
        std::fs::write(&latin, [b'a', 0xE7, 0xE3, b'o']).unwrap();
        assert_eq!(read_path(&utf8), "ação");
        assert_eq!(read_path(&latin), "ação");
        assert_eq!(read_path_with(&latin, Charset::Utf8), EMPTY);
        assert_eq!(read_path(folder.join("missing")), EMPTY);
        std::fs::remove_dir_all(folder).unwrap();
    }

    struct Broken;

    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("broken"))
        }
    }

    #[test]
    fn streams_are_read_whole_and_a_failure_is_empty() {
        assert_eq!(read_stream("text".as_bytes()), "text");
        assert_eq!(read_stream(Broken), EMPTY);
    }

    #[test]
    fn bytes_that_are_not_utf8_fall_back_to_iso_8859_1() {
        assert_eq!(read_bytes("hello".as_bytes()), "hello");
        assert_eq!(read_bytes(&[0xE9]), "é");
        assert_eq!(decode(&[0xE9], Charset::Utf8), EMPTY);
    }

    fn is_v4(text: &str) -> bool {
        let bytes = text.as_bytes();
        let hex = |range: std::ops::Range<usize>| {
            bytes[range].iter().all(|b| b"0123456789abcdef".contains(b))
        };
        bytes.len() == 36
            && [8, 13, 18, 23].iter().all(|&i| bytes[i] == b'-')
            && hex(0..8)
            && hex(9..13)
            && bytes[14] == b'4'
            && hex(15..18)
            && b"89ab".contains(&bytes[19])
            && hex(20..23)
            && hex(24..36)
    }

    #[test]
    fn uuid_is_canonical_version_4_and_unique() {
        let mut seen = HashSet::new();
        for _ in 0..100_000 {
            let text = uuid();
            assert!(is_v4(&text), "{text}");
            assert!(seen.insert(text));
        }
    }
}
