//! Objetos do PDF e o analisador léxico/sintático (arquivo e fluxos de conteúdo).

use std::collections::BTreeMap;
use std::rc::Rc;

pub(super) type Dict = BTreeMap<String, Obj>;

/// Um fluxo: o dicionário e os bytes crus (ainda cifrados e codificados).
#[derive(Debug, PartialEq)]
pub(super) struct Stream {
    pub dict: Dict,
    pub raw: Vec<u8>,
    /// (número, geração) do objeto, para decifrar; `None` se vem de um fluxo de objetos.
    pub id: Option<(u32, u16)>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Obj {
    Null,
    Bool(bool),
    Int(i64),
    Real(f64),
    Str(Vec<u8>),
    Name(String),
    Array(Vec<Obj>),
    Dict(Dict),
    Stream(Rc<Stream>),
    Ref(u32, u16),
    /// Palavra-chave solta (operador de fluxo de conteúdo, `obj`, `endobj`, …).
    Op(String),
}

impl Obj {
    pub(super) fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Int(n) => Some(*n as f64),
            Self::Real(x) => Some(*x),
            _ => None,
        }
    }

    pub(super) fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Int(n) => Some(*n),
            Self::Real(x) => Some(*x as i64),
            _ => None,
        }
    }

    pub(super) fn as_name(&self) -> Option<&str> {
        if let Self::Name(name) = self {
            Some(name)
        } else {
            None
        }
    }

    pub(super) fn as_array(&self) -> Option<&[Obj]> {
        if let Self::Array(items) = self {
            Some(items)
        } else {
            None
        }
    }

    /// O dicionário de um dicionário ou de um fluxo.
    pub(super) fn as_dict(&self) -> Option<&Dict> {
        match self {
            Self::Dict(dict) => Some(dict),
            Self::Stream(stream) => Some(&stream.dict),
            _ => None,
        }
    }
}

pub(super) fn is_space(byte: u8) -> bool {
    matches!(byte, 0 | 9 | 10 | 12 | 13 | 32)
}

fn is_delimiter(byte: u8) -> bool {
    matches!(
        byte,
        b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%'
    )
}

const MAX_DEPTH: usize = 64;

pub(super) struct Parser<'a> {
    pub data: &'a [u8],
    pub pos: usize,
    /// Reconhece `n g R` como referência (arquivo), não em fluxos de conteúdo.
    refs: bool,
}

impl<'a> Parser<'a> {
    pub(super) fn new(data: &'a [u8], pos: usize, refs: bool) -> Self {
        Self { data, pos, refs }
    }

    pub(super) fn skip_space(&mut self) {
        while let Some(&byte) = self.data.get(self.pos) {
            if is_space(byte) {
                self.pos += 1;
            } else if byte == b'%' {
                while self
                    .data
                    .get(self.pos)
                    .is_some_and(|&b| b != b'\n' && b != b'\r')
                {
                    self.pos += 1;
                }
            } else {
                break;
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.data.get(self.pos).copied()
    }

    /// O próximo objeto (ou palavra-chave); `None` no fim ou em erro de sintaxe.
    pub(super) fn parse(&mut self) -> Option<Obj> {
        self.parse_depth(0)
    }

    fn parse_depth(&mut self, depth: usize) -> Option<Obj> {
        if depth > MAX_DEPTH {
            return None;
        }
        self.skip_space();
        let byte = self.peek()?;
        match byte {
            b'/' => {
                self.pos += 1;
                Some(Obj::Name(self.name()))
            }
            b'(' => Some(Obj::Str(self.literal_string())),
            b'<' if self.data.get(self.pos + 1) == Some(&b'<') => {
                self.pos += 2;
                let mut dict = Dict::new();
                loop {
                    self.skip_space();
                    if self.data[self.pos.min(self.data.len())..].starts_with(b">>") {
                        self.pos += 2;
                        return Some(Obj::Dict(dict));
                    }
                    let key = match self.parse_depth(depth + 1)? {
                        Obj::Name(name) => name,
                        Obj::Op(_) => return None,
                        _ => continue,
                    };
                    self.skip_space();
                    if self.data[self.pos.min(self.data.len())..].starts_with(b">>") {
                        self.pos += 2;
                        return Some(Obj::Dict(dict));
                    }
                    let value = self.parse_depth(depth + 1)?;
                    if let Obj::Op(_) = value {
                        return None;
                    }
                    dict.insert(key, value);
                }
            }
            b'<' => Some(Obj::Str(self.hex_string())),
            b'[' => {
                self.pos += 1;
                let mut items = Vec::new();
                loop {
                    self.skip_space();
                    if self.peek()? == b']' {
                        self.pos += 1;
                        return Some(Obj::Array(items));
                    }
                    match self.parse_depth(depth + 1)? {
                        Obj::Op(_) => return None,
                        item => items.push(item),
                    }
                }
            }
            b']' | b')' | b'>' | b'{' | b'}' => {
                self.pos += 1;
                Some(Obj::Op((byte as char).to_string()))
            }
            b'+' | b'-' | b'.' | b'0'..=b'9' => Some(self.number_or_ref()),
            _ => {
                let start = self.pos;
                while self
                    .peek()
                    .is_some_and(|b| !is_space(b) && !is_delimiter(b))
                {
                    self.pos += 1;
                }
                let word = String::from_utf8_lossy(&self.data[start..self.pos]).into_owned();
                Some(match word.as_str() {
                    "true" => Obj::Bool(true),
                    "false" => Obj::Bool(false),
                    "null" => Obj::Null,
                    _ => Obj::Op(word),
                })
            }
        }
    }

    fn name(&mut self) -> String {
        let mut bytes = Vec::new();
        while let Some(byte) = self.peek() {
            if is_space(byte) || is_delimiter(byte) {
                break;
            }
            self.pos += 1;
            if byte == b'#'
                && let Some(hex) = self.data.get(self.pos..self.pos + 2)
                && let Some(value) = std::str::from_utf8(hex)
                    .ok()
                    .and_then(|h| u8::from_str_radix(h, 16).ok())
            {
                bytes.push(value);
                self.pos += 2;
            } else {
                bytes.push(byte);
            }
        }
        String::from_utf8_lossy(&bytes).into_owned()
    }

    fn literal_string(&mut self) -> Vec<u8> {
        self.pos += 1;
        let mut out = Vec::new();
        let mut depth = 1;
        while let Some(byte) = self.peek() {
            self.pos += 1;
            match byte {
                b'(' => {
                    depth += 1;
                    out.push(byte);
                }
                b')' => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                    out.push(byte);
                }
                b'\\' => {
                    let Some(next) = self.peek() else { break };
                    self.pos += 1;
                    match next {
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'\r' => {
                            if self.peek() == Some(b'\n') {
                                self.pos += 1;
                            }
                        }
                        b'\n' => {}
                        b'0'..=b'7' => {
                            let mut value = u32::from(next - b'0');
                            for _ in 0..2 {
                                match self.peek() {
                                    Some(digit @ b'0'..=b'7') => {
                                        value = value * 8 + u32::from(digit - b'0');
                                        self.pos += 1;
                                    }
                                    _ => break,
                                }
                            }
                            out.push(value as u8);
                        }
                        other => out.push(other),
                    }
                }
                b'\r' => {
                    // fim de linha dentro de string vale \n
                    if self.peek() == Some(b'\n') {
                        self.pos += 1;
                    }
                    out.push(b'\n');
                }
                _ => out.push(byte),
            }
        }
        out
    }

    fn hex_string(&mut self) -> Vec<u8> {
        self.pos += 1;
        let mut out = Vec::new();
        let mut high: Option<u8> = None;
        while let Some(byte) = self.peek() {
            self.pos += 1;
            if byte == b'>' {
                break;
            }
            let Some(digit) = (byte as char).to_digit(16) else {
                continue;
            };
            match high.take() {
                Some(h) => out.push(h << 4 | digit as u8),
                None => high = Some(digit as u8),
            }
        }
        if let Some(h) = high {
            out.push(h << 4);
        }
        out
    }

    fn number_token(&mut self) -> &'a [u8] {
        let start = self.pos;
        while self
            .peek()
            .is_some_and(|b| !is_space(b) && !is_delimiter(b))
        {
            self.pos += 1;
        }
        &self.data[start..self.pos]
    }

    fn number_or_ref(&mut self) -> Obj {
        let token = self.number_token();
        let text = String::from_utf8_lossy(token);
        let Some(number) = parse_number(&text) else {
            return Obj::Op(text.into_owned());
        };
        if self.refs
            && let Obj::Int(object) = number
            && object >= 0
            && token.iter().all(u8::is_ascii_digit)
        {
            let save = self.pos;
            self.skip_space();
            let generation = self.number_token();
            if !generation.is_empty() && generation.iter().all(u8::is_ascii_digit) {
                self.skip_space();
                if self.peek() == Some(b'R')
                    && self
                        .data
                        .get(self.pos + 1)
                        .is_none_or(|&b| is_space(b) || is_delimiter(b))
                {
                    self.pos += 1;
                    let generation = String::from_utf8_lossy(generation)
                        .parse::<u16>()
                        .unwrap_or(0);
                    return Obj::Ref(object as u32, generation);
                }
            }
            self.pos = save;
        }
        number
    }
}

/// Número do PDF: tolera `--1`, `+.5`, `1.` e `1.2.3`.
fn parse_number(text: &str) -> Option<Obj> {
    let trimmed = text.trim_start_matches(['+', '-']);
    let negative = text.starts_with('-');
    if trimmed.is_empty() || !trimmed.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return None;
    }
    if trimmed.contains('.') {
        let mut parts = trimmed.splitn(3, '.');
        let whole = parts.next().unwrap_or("");
        let fraction = parts.next().unwrap_or("");
        let value: f64 = format!(
            "{}.{}",
            if whole.is_empty() { "0" } else { whole },
            if fraction.is_empty() { "0" } else { fraction }
        )
        .parse()
        .ok()?;
        Some(Obj::Real(if negative { -value } else { value }))
    } else {
        let value: i64 = trimmed.parse().ok().or(Some(i64::MAX))?;
        Some(Obj::Int(if negative { -value } else { value }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Option<Obj> {
        Parser::new(text.as_bytes(), 0, true).parse()
    }

    #[test]
    fn scalars() {
        assert_eq!(parse("  42"), Some(Obj::Int(42)));
        assert_eq!(parse("-1.5"), Some(Obj::Real(-1.5)));
        assert_eq!(parse("--2"), Some(Obj::Int(-2)));
        assert_eq!(parse(".5"), Some(Obj::Real(0.5)));
        assert_eq!(parse("true"), Some(Obj::Bool(true)));
        assert_eq!(parse("/A#20B"), Some(Obj::Name("A B".into())));
        assert_eq!(parse("Tj"), Some(Obj::Op("Tj".into())));
    }

    #[test]
    fn strings() {
        assert_eq!(
            parse("(a\\(b\\)\\101\\n(c))"),
            Some(Obj::Str(b"a(b)A\n(c)".to_vec()))
        );
        assert_eq!(parse("<48 65 6c6C6f7>"), Some(Obj::Str(b"Hellop".to_vec())));
        assert_eq!(
            parse("(line\\\nnext)"),
            Some(Obj::Str(b"linenext".to_vec()))
        );
    }

    #[test]
    fn containers_and_references() {
        let obj = parse("<< /K [1 2 0 R (x)] /D << /N null >> % c\n /E 5 >>");
        let Some(Obj::Dict(dict)) = obj else {
            panic!("not a dict")
        };
        assert_eq!(
            dict["K"],
            Obj::Array(vec![Obj::Int(1), Obj::Ref(2, 0), Obj::Str(b"x".to_vec())])
        );
        assert_eq!(dict["E"], Obj::Int(5));
        assert!(matches!(dict["D"], Obj::Dict(_)));
    }

    #[test]
    fn content_streams_do_not_see_references() {
        let mut parser = Parser::new(b"1 0 R", 0, false);
        assert_eq!(parser.parse(), Some(Obj::Int(1)));
        assert_eq!(parser.parse(), Some(Obj::Int(0)));
        assert_eq!(parser.parse(), Some(Obj::Op("R".into())));
    }

    #[test]
    fn broken_input_is_none() {
        assert_eq!(parse("[1 2"), None);
        assert_eq!(parse("<< /A"), None);
        assert_eq!(parse(""), None);
    }
}
