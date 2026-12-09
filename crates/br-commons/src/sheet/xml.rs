//! Tokenizador XML mínimo e privado do módulo `sheet`: o bastante para as partes de um `XLSX`.
//!
//! A ser substituído por `lang::xml` quando ele existir (DRC-33); por isso fica fora da API pública. Entrega eventos em fluxo,
//! com nomes locais (sem prefixo de namespace), entidades resolvidas e `CDATA` como texto. Não valida: ignora declaração,
//! comentários, instruções de processamento e `DOCTYPE`.

/// Um evento do fluxo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Event {
    /// Abre um elemento: nome local e atributos (nome local, valor); `empty` se for `<a/>` (o `End` vem em seguida).
    Start {
        name: String,
        attrs: Vec<(String, String)>,
    },
    /// Fecha um elemento.
    End { name: String },
    /// Texto (entidades resolvidas).
    Text(String),
}

impl Event {
    /// O valor do atributo `key`, se este for um `Start` que o tem.
    pub(super) fn attr(&self, key: &str) -> Option<&str> {
        match self {
            Self::Start { attrs, .. } => attrs
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value.as_str()),
            _ => None,
        }
    }
}

/// Lê `text` até o fim e devolve os eventos; `None` se estiver malformado (marca aberta, atributo sem aspas).
pub(super) fn tokenize(text: &str) -> Option<Vec<Event>> {
    let bytes = text.as_bytes();
    let mut events = Vec::new();
    let mut pos = 0;
    // pula o BOM
    if text.starts_with('\u{feff}') {
        pos = 3;
    }
    while pos < bytes.len() {
        if bytes[pos] != b'<' {
            let end = text[pos..].find('<').map_or(bytes.len(), |at| pos + at);
            let raw = &text[pos..end];
            // espaço entre elementos não é texto de interesse, mas `<t> </t>` precisa dele: o chamador decide
            events.push(Event::Text(unescape(raw)));
            pos = end;
            continue;
        }
        let rest = &text[pos..];
        if rest.starts_with("<!--") {
            pos += rest.find("-->")? + 3;
        } else if rest.starts_with("<![CDATA[") {
            let end = rest.find("]]>")?;
            events.push(Event::Text(rest[9..end].to_owned()));
            pos += end + 3;
        } else if rest.starts_with("<?") {
            pos += rest.find("?>")? + 2;
        } else if rest.starts_with("<!") {
            pos += doctype_len(rest)?;
        } else if let Some(stripped) = rest.strip_prefix("</") {
            let end = stripped.find('>')?;
            events.push(Event::End {
                name: local(stripped[..end].trim()).to_owned(),
            });
            pos += end + 3;
        } else {
            let (event, empty, used) = start_tag(rest)?;
            if empty {
                let name = if let Event::Start { name, .. } = &event {
                    name.clone()
                } else {
                    String::new()
                };
                events.push(event);
                events.push(Event::End { name });
            } else {
                events.push(event);
            }
            pos += used;
        }
    }
    Some(events)
}

fn doctype_len(rest: &str) -> Option<usize> {
    let mut depth = 0i32;
    for (at, ch) in rest.char_indices() {
        match ch {
            '<' => depth += 1,
            '>' => {
                depth -= 1;
                if depth == 0 {
                    return Some(at + 1);
                }
            }
            _ => {}
        }
    }
    None
}

fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

/// Lê `<nome a="b" c='d'>` ou `<nome/>`: o evento, se vazio, e quantos bytes usou.
fn start_tag(rest: &str) -> Option<(Event, bool, usize)> {
    let bytes = rest.as_bytes();
    let mut pos = 1;
    let name_end = rest[pos..]
        .find(|ch: char| ch.is_whitespace() || ch == '>' || ch == '/')
        .map(|at| pos + at)?;
    let name = local(&rest[pos..name_end]).to_owned();
    pos = name_end;
    let mut attrs = Vec::new();
    loop {
        while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        match *bytes.get(pos)? {
            b'>' => return Some((Event::Start { name, attrs }, false, pos + 1)),
            b'/' => {
                return (*bytes.get(pos + 1)? == b'>').then_some((
                    Event::Start { name, attrs },
                    true,
                    pos + 2,
                ));
            }
            _ => {
                let key_end = pos
                    + rest[pos..].find(|ch: char| ch == '=' || ch.is_whitespace() || ch == '>')?;
                let key = local(&rest[pos..key_end]).to_owned();
                pos = key_end;
                while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
                    pos += 1;
                }
                if *bytes.get(pos)? != b'=' {
                    return None;
                }
                pos += 1;
                while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
                    pos += 1;
                }
                let quote = *bytes.get(pos)?;
                if quote != b'"' && quote != b'\'' {
                    return None;
                }
                let value_end = pos + 1 + rest[pos + 1..].find(quote as char)?;
                attrs.push((key, unescape(&rest[pos + 1..value_end])));
                pos = value_end + 1;
            }
        }
    }
}

/// Resolve `&amp;`, `&lt;`, `&gt;`, `&quot;`, `&apos;` e `&#N;`/`&#xH;`; o que não reconhece fica como está.
pub(super) fn unescape(raw: &str) -> String {
    if !raw.contains('&') {
        return raw.to_owned();
    }
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let Some(end) = rest.find(';').filter(|&end| end <= 10) else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let entity = &rest[1..end];
        let resolved = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => entity.strip_prefix('#').and_then(|number| {
                let code = match number.strip_prefix(['x', 'X']) {
                    Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                    None => number.parse().ok()?,
                };
                char::from_u32(code)
            }),
        };
        if let Some(ch) = resolved {
            out.push(ch);
            rest = &rest[end + 1..];
        } else {
            out.push('&');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}

/// Resolve os escapes `_xHHHH_` do OOXML (um caractere UTF-16), como `_x000D_`.
pub(super) fn unescape_ooxml(text: &str) -> String {
    if !text.contains("_x") {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '_'
            && i + 6 < chars.len()
            && chars[i + 1] == 'x'
            && chars[i + 6] == '_'
            && chars[i + 2..i + 6].iter().all(char::is_ascii_hexdigit)
        {
            let hex: String = chars[i + 2..i + 6].iter().collect();
            if let Some(ch) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                out.push(ch);
                i += 7;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(events: &[Event]) -> Vec<String> {
        events
            .iter()
            .map(|event| match event {
                Event::Start { name, .. } => format!("<{name}"),
                Event::End { name } => format!("/{name}"),
                Event::Text(text) => format!("'{text}'"),
            })
            .collect()
    }

    #[test]
    fn elements_attributes_and_text() {
        let xml = "<?xml version=\"1.0\"?>\n<!-- c --><x:a xmlns:x=\"u\" k='1' x:j=\"a &amp; b\"><b/>t &lt;1&gt; <![CDATA[<raw>]]></x:a>";
        let events = tokenize(xml).unwrap_or_default();
        assert_eq!(
            names(&events),
            ["'\n'", "<a", "<b", "/b", "'t <1> '", "'<raw>'", "/a"]
        );
        assert_eq!(events[1].attr("j"), Some("a & b"));
        assert_eq!(events[1].attr("k"), Some("1"));
        assert_eq!(events[1].attr("zz"), None);
    }

    #[test]
    fn malformed_is_none() {
        assert_eq!(tokenize("<a b=c>"), None);
        assert_eq!(tokenize("<a"), None);
        assert_eq!(tokenize("<!-- x"), None);
    }

    #[test]
    fn entities() {
        assert_eq!(unescape("&#233;&#xe9;&amp;&bogus; & x"), "éé&&bogus; & x");
        assert_eq!(unescape_ooxml("a_x000D_b_x00zz_c"), "a\rb_x00zz_c");
    }
}
