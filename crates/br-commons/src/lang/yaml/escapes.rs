//! Os escapes de um escalar entre aspas duplas: barra invertida, aspas, caracteres de controle e pontos de código
//! (`x`, `u` e `U` com 2, 4 ou 8 dígitos hexadecimais).

use super::lines::{self, Line};
use crate::serializer::error::Result;

fn simple(code: char) -> Option<char> {
    Some(match code {
        '\\' => '\\',
        '"' => '"',
        '/' => '/',
        ' ' => ' ',
        '0' => '\0',
        'a' => '\u{7}',
        'b' => '\u{8}',
        't' => '\t',
        'n' => '\n',
        'v' => '\u{b}',
        'f' => '\u{c}',
        'r' => '\r',
        'e' => '\u{1b}',
        'N' => '\u{85}',
        '_' => '\u{a0}',
        _ => return None,
    })
}

fn digits(code: char) -> Option<usize> {
    match code {
        'x' => Some(2),
        'u' => Some(4),
        'U' => Some(8),
        _ => None,
    }
}

/// Acrescenta o caractere escapado em `backslash` e devolve o índice depois do escape.
pub(super) fn unescape(
    line: &Line,
    text: &str,
    backslash: usize,
    value: &mut String,
) -> Result<usize> {
    let Some(code) = text[backslash + 1..].chars().next() else {
        return Err(lines::unexpected(line));
    };
    let after = backslash + 1 + code.len_utf8();
    if let Some(character) = simple(code) {
        value.push(character);
        return Ok(after);
    }
    let Some(count) = digits(code) else {
        return Err(lines::unexpected(line));
    };
    let end = after + count;
    let character = text
        .get(after..end)
        .filter(|hex| hex.chars().all(|c| c.is_ascii_hexdigit()))
        .and_then(|hex| u32::from_str_radix(hex, 16).ok())
        .and_then(char::from_u32)
        .ok_or_else(|| lines::unexpected(line))?;
    value.push(character);
    Ok(end)
}
