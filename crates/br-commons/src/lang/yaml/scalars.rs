//! Os escalares e as chaves de uma linha. Um escalar simples segue o esquema core do YAML 1.2: `null`, `~` e nada são
//! nulos; `true`/`false`; inteiros (decimal, `0x`, `0o`) como `Int` ou `Big`; decimais (`.inf`, `.nan`) como `Float`; o
//! resto é texto. Um escalar entre aspas é sempre texto.

use super::escapes::unescape;
use super::flow::flow;
use super::lines::{self, Line};
use crate::serializer::error::Result;
use crate::serializer::{Node, Processor};

/// Caracteres que não iniciam um escalar simples e que o YAML trataria como âncora, alias ou tag.
const UNSUPPORTED_START: &str = "&*!";
const RESERVED_START: &str = "@`|>";

/// O que um escalar simples significa; texto quando não é outra coisa.
pub(super) fn resolve(plain: &str) -> Node {
    match plain {
        "" | "null" | "Null" | "NULL" | "~" => return Node::Null,
        "true" | "True" | "TRUE" => return Node::Bool(true),
        "false" | "False" | "FALSE" => return Node::Bool(false),
        ".nan" | ".NaN" | ".NAN" => return Node::Float(f64::NAN),
        _ => {}
    }
    let (sign, digits) = match plain.as_bytes().first() {
        Some(b'-') => ("-", &plain[1..]),
        Some(b'+') => ("", &plain[1..]),
        _ => ("", plain),
    };
    if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
        return Node::integer(&format!("{sign}{digits}"));
    }
    if let Some(node) = radix(plain, "0x", 16).or_else(|| radix(plain, "0o", 8)) {
        return node;
    }
    if matches!(digits, ".inf" | ".Inf" | ".INF") {
        return Node::Float(if sign == "-" {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        });
    }
    if is_float(plain)
        && let Ok(value) = plain.parse::<f64>()
    {
        return Node::Float(value);
    }
    Node::Text(plain.to_owned())
}

/// `0x1F` e `0o17`: sem sinal.
fn radix(plain: &str, prefix: &str, base: u32) -> Option<Node> {
    let digits = plain.strip_prefix(prefix)?;
    if digits.is_empty() || !digits.chars().all(|c| c.is_digit(base)) {
        return None;
    }
    let value = u128::from_str_radix(digits, base).ok()?;
    Some(Node::integer(&value.to_string()))
}

/// `[-+]?(\.[0-9]+|[0-9]+(\.[0-9]*)?)([eE][-+]?[0-9]+)?`
fn is_float(text: &str) -> bool {
    let bytes = text.as_bytes();
    let digits = |from: usize| {
        bytes[from..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .count()
    };
    let mut i = usize::from(matches!(bytes.first(), Some(b'-' | b'+')));
    let before = digits(i);
    i += before;
    let mut valid = before > 0;
    if bytes.get(i) == Some(&b'.') {
        i += 1;
        let after = digits(i);
        i += after;
        valid = before > 0 || after > 0;
    }
    if valid && matches!(bytes.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(bytes.get(i), Some(b'-' | b'+')) {
            i += 1;
        }
        let exponent = digits(i);
        i += exponent;
        valid = exponent > 0;
    }
    valid && i == bytes.len()
}

/// Um valor escrito na linha, enviado a `processor`: coleção de fluxo, escalar entre aspas ou escalar simples.
pub(super) fn inline(line: &Line, text: &str, processor: &mut dyn Processor) -> Result<()> {
    match text.chars().next() {
        Some('[' | '{') => flow(line, text, processor),
        Some('"' | '\'') => {
            let (value, end) = quoted(line, text, 0)?;
            if end != text.len() {
                return Err(lines::unexpected(line));
            }
            processor.scalar(&Node::Text(value));
            Ok(())
        }
        _ => {
            processor.scalar(&plain(line, text)?);
            Ok(())
        }
    }
}

/// Um escalar simples sozinho: o que não pode começar nem aparecer em um é recusado.
pub(super) fn plain(line: &Line, text: &str) -> Result<Node> {
    let first = text.chars().next().unwrap_or(' ');
    if UNSUPPORTED_START.contains(first) {
        return Err(lines::unsupported(line, &first.to_string()));
    }
    if RESERVED_START.contains(first) || text.contains(": ") {
        return Err(lines::unexpected(line));
    }
    Ok(resolve(text))
}

/// Onde termina a chave de uma entrada de mapa, o índice do `:`; `None` quando a linha não é entrada. Chave entre aspas
/// termina no fecho; chave simples no primeiro `:` seguido de espaço ou do fim.
pub(super) fn key_end(line: &Line, text: &str) -> Result<Option<usize>> {
    match text.chars().next() {
        Some('[' | '{') | None => Ok(None),
        Some('?') => Err(lines::unsupported(line, "?")),
        Some('"' | '\'') => {
            let (_, end) = quoted(line, text, 0)?;
            let after = end + text[end..].chars().take_while(|&c| c == ' ').count();
            Ok(separator(text, after).then_some(after))
        }
        Some(_) => Ok((0..text.len()).find(|&i| separator(text, i))),
    }
}

fn separator(text: &str, colon: usize) -> bool {
    let bytes = text.as_bytes();
    bytes.get(colon) == Some(&b':') && (colon + 1 == bytes.len() || bytes[colon + 1] == b' ')
}

/// A chave, sempre texto: `true` ou `8080` como chave ficam como escritos.
pub(super) fn key(line: &Line, text: &str) -> Result<String> {
    let Some(first) = text.chars().next() else {
        return Err(lines::unexpected(line));
    };
    if first == '"' || first == '\'' {
        return Ok(quoted(line, text, 0)?.0);
    }
    if UNSUPPORTED_START.contains(first) {
        return Err(lines::unsupported(line, &first.to_string()));
    }
    Ok(text.to_owned())
}

/// Um escalar entre aspas a partir de `start`, e o índice logo depois do fecho.
pub(super) fn quoted(line: &Line, text: &str, start: usize) -> Result<(String, usize)> {
    let quote = text[start..].chars().next().unwrap_or('"');
    let mut value = String::new();
    let mut i = start + 1;
    while let Some(c) = text[i..].chars().next() {
        if c == quote && !doubled(text, i, quote) {
            return Ok((value, i + 1));
        }
        if quote == '"' && c == '\\' {
            i = unescape(line, text, i, &mut value)?;
            continue;
        }
        value.push(c);
        i += if quote == '\'' && c == '\'' {
            2
        } else {
            c.len_utf8()
        };
    }
    Err(lines::unclosed(line))
}

/// `''` entre aspas simples é uma aspa, não o fim.
fn doubled(text: &str, i: usize, quote: char) -> bool {
    quote == '\'' && text.as_bytes().get(i + 1) == Some(&b'\'')
}
