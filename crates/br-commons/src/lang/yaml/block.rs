//! Um escalar de bloco literal (`|`) ou dobrado (`>`), lido das linhas cruas abaixo do cabeçalho: a indentação é a da sua
//! primeira linha com conteúdo e ele termina na primeira linha com conteúdo menos indentada. Terminação: `clip` (uma quebra
//! final), `-` (nenhuma) ou `+` (todas). Dobrar junta linhas com um espaço, mantém uma quebra por linha vazia e as quebras em
//! volta de linhas mais indentadas. Indentação explícita não é suportada.

use super::lines::{self, Line};
use crate::serializer::error::Result;

/// O texto e o número da última linha crua com conteúdo que ele cobre.
pub(super) struct Read {
    pub text: String,
    pub last: usize,
}

/// Se `text` é um cabeçalho de bloco: `|` ou `>` e os modificadores `-`, `+` ou dígitos.
pub(super) fn is_header(text: &str) -> bool {
    let mut chars = text.chars();
    matches!(chars.next(), Some('|' | '>'))
        && chars.all(|c| c == '-' || c == '+' || c.is_ascii_digit())
}

/// O bloco abaixo de `header`, cuja chave ou item está em `indent`.
pub(super) fn read(raw: &[String], header: &Line, indicator: &str, indent: usize) -> Result<Read> {
    let modifiers = &indicator[1..];
    if !matches!(modifiers, "" | "-" | "+") {
        return Err(lines::unsupported(header, indicator));
    }
    let body = body(raw, header.number, indent);
    let folded = indicator.starts_with('>');
    let text = join(folded, &body.lines[..body.content]);
    Ok(Read {
        text: chomp(&text, modifiers, body.lines.len() - body.content),
        last: body.last,
    })
}

/// As linhas de um bloco; `content`: quantas terminam na última com conteúdo.
struct Body {
    lines: Vec<String>,
    content: usize,
    last: usize,
}

fn body(raw: &[String], from: usize, indent: usize) -> Body {
    let mut lines: Vec<String> = Vec::new();
    let mut column: Option<usize> = None;
    let mut content = 0;
    let mut last = from;
    for (i, line) in raw.iter().enumerate().skip(from) {
        if line.trim().is_empty() {
            lines.push(String::new());
            continue;
        }
        let line_indent = line.chars().count() - line.trim_start().chars().count();
        let column = *column.get_or_insert(line_indent);
        if line_indent < column || line_indent <= indent {
            break;
        }
        lines.push(line.chars().skip(column).collect());
        content = lines.len();
        last = i + 1;
    }
    Body {
        lines,
        content,
        last,
    }
}

fn join(folded: bool, lines: &[String]) -> String {
    if !folded {
        return lines.join("\n");
    }
    let mut text = String::new();
    let mut empty = 0;
    let mut previous: Option<&str> = None;
    for line in lines {
        if line.is_empty() {
            empty += 1;
            continue;
        }
        text.push_str(&fold(previous, empty, line));
        text.push_str(line);
        previous = Some(line);
        empty = 0;
    }
    text
}

/// O que junta `line` à anterior: uma quebra por linha vazia entre elas, senão um espaço, ou uma quebra em volta de linhas
/// mais indentadas.
fn fold(previous: Option<&str>, empty: usize, line: &str) -> String {
    match previous {
        None => "\n".repeat(empty),
        Some(_) if empty > 0 => "\n".repeat(empty),
        Some(previous) if line.starts_with(' ') || previous.starts_with(' ') => "\n".to_owned(),
        Some(_) => " ".to_owned(),
    }
}

/// As quebras finais: `trailing` linhas vazias vieram depois da última com conteúdo.
fn chomp(text: &str, modifiers: &str, trailing: usize) -> String {
    match modifiers {
        "-" => text.to_owned(),
        "+" if text.is_empty() => "\n".repeat(trailing),
        "+" => format!("{text}\n{}", "\n".repeat(trailing)),
        _ if text.is_empty() => String::new(),
        _ => format!("{text}\n"),
    }
}
