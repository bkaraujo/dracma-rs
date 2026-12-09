//! As linhas de um texto YAML que têm conteúdo, sem comentários: linhas em branco e de comentário caem, um `---` inicial
//! abre o documento e `...` o encerra. Tabulação na indentação, segundo documento e diretivas são recusados.

use crate::locale::{ErrorKey, Value};
use crate::serializer::error::{Result, SerializerError};

const START: &str = "---";
const END: &str = "...";

/// Uma linha com conteúdo: o número (a partir de 1), a indentação e o texto sem o comentário.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Line {
    pub number: usize,
    pub indent: usize,
    pub text: String,
}

/// As linhas do texto cru.
pub(super) fn of(raw: &[String]) -> Result<Vec<Line>> {
    let mut lines = Vec::new();
    for (i, text) in raw.iter().enumerate() {
        let Some(line) = line(text, i + 1)? else {
            continue;
        };
        if marks(&line, START) {
            if lines.is_empty() {
                continue;
            }
            return Err(unsupported(&line, START));
        }
        if marks(&line, END) {
            break;
        }
        lines.push(line);
    }
    Ok(lines)
}

fn marks(line: &Line, marker: &str) -> bool {
    line.indent == 0 && line.text == marker
}

/// A linha com conteúdo, ou `None` para linha em branco ou de comentário.
fn line(raw: &str, number: usize) -> Result<Option<Line>> {
    let indent = raw.chars().take_while(|&c| c == ' ').count();
    let text = without_comment(&raw[indent..]).trim_end().to_owned();
    if text.is_empty() {
        return Ok(None);
    }
    let line = Line {
        number,
        indent,
        text,
    };
    if line.text.starts_with('\t') {
        return Err(SerializerError::invalid(
            ErrorKey::YamlTab,
            &[number.to_string().into()],
        ));
    }
    if line.text.starts_with('%') {
        return Err(unsupported(&line, "%"));
    }
    Ok(Some(line))
}

/// `text` até um `#` que abre comentário: no começo ou depois de espaço, fora de aspas. Aspas só abrem onde um escalar
/// pode começar: o apóstrofo de `it's` é texto.
pub(super) fn without_comment(text: &str) -> &str {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut quote = '\0';
    let mut previous = '\0';
    let mut i = 0;
    while i < chars.len() {
        let (at, c) = chars[i];
        let next = chars.get(i + 1).map(|&(_, n)| n);
        if (quote == '"' && c == '\\') || (quote == '\'' && c == '\'' && next == Some('\'')) {
            i += 1;
        } else if quote != '\0' {
            if c == quote {
                quote = '\0';
            }
        } else if c == '#' && (i == 0 || chars[i - 1].1.is_whitespace()) {
            return &text[..at];
        } else if (c == '"' || c == '\'') && "\0:-[{,?".contains(previous) {
            quote = c;
        }
        if !c.is_whitespace() {
            previous = c;
        }
        i += 1;
    }
    text
}

/// Recurso de YAML que o subconjunto não aceita, com a linha.
pub(super) fn unsupported(line: &Line, feature: &str) -> SerializerError {
    SerializerError::invalid(
        ErrorKey::YamlUnsupported,
        &[line.number.to_string().into(), Value::from(feature)],
    )
}

/// Conteúdo fora de lugar na linha.
pub(super) fn unexpected(line: &Line) -> SerializerError {
    SerializerError::invalid(
        ErrorKey::YamlUnexpected,
        &[
            line.number.to_string().into(),
            Value::from(line.text.as_str()),
        ],
    )
}

/// Aspas ou colchete sem fechamento.
pub(super) fn unclosed(line: &Line) -> SerializerError {
    SerializerError::invalid(ErrorKey::YamlUnclosed, &[line.number.to_string().into()])
}

/// Chave repetida no mesmo mapa.
pub(super) fn duplicate(line: &Line, key: &str) -> SerializerError {
    SerializerError::invalid(
        ErrorKey::YamlDuplicateKey,
        &[line.number.to_string().into(), Value::from(key)],
    )
}

/// Indentação fora de lugar.
pub(super) fn indentation(line: &Line) -> SerializerError {
    SerializerError::invalid(ErrorKey::YamlIndentation, &[line.number.to_string().into()])
}
