//! O formato JSON: texto para a representação comum (lida por [`Serializer`](crate::serializer::Serializer)) e qualquer valor para texto. Codec escrito à
//! mão, sem biblioteca de terceiros: o formato de fio fica sob controle do produto.
//!
//! Números: inteiro sem fração nem expoente é `Int` (ou `Big` se passar de 64 bits), o resto é `Float`. Chave repetida
//! em objeto: a última vale. `NaN` e infinito não existem em JSON: saem como `null`.

use crate::locale::{ErrorKey, Value};
use crate::serializer::error::{Result, SerializerError};
use crate::serializer::node::{Node, float_text};
use crate::serializer::{Document, Emitter, Format, Policy, Printer, Processor, Repeated, ToJson};
use std::collections::BTreeSet;
use std::sync::Arc;

/// Lê e valida o texto; texto igual dentro da janela do cache devolve o mesmo documento.
pub fn from(text: &str) -> Result<Arc<Document>> {
    JsonFormat::new(false).read_text(text)
}

/// A árvore simples do texto (mapas, listas, escalares), imutável: para copiar, editar e [`write`] de volta.
pub fn tree(text: &str) -> Result<Option<Node>> {
    JsonFormat::new(false).tree(text)
}

/// Serializa qualquer [`ToJson`]: escalares, `Vec`, `Option`, mapas, `struct`s com `json_record!`, [`Serializer`](crate::serializer::Serializer)s.
pub fn write<T: ToJson + ?Sized>(value: &T) -> Result<String> {
    JsonFormat::new(false).write_node(&value.to_json())
}

/// Como [`write`], indentado de dois, um membro ou item por linha.
pub fn pretty<T: ToJson + ?Sized>(value: &T) -> Result<String> {
    JsonFormat::new(true).write_node(&value.to_json())
}

/// Os eventos do texto: com [`Pipeline`](crate::serializer::Pipeline), em qualquer processador; o impressor de outro formato converte.
pub fn emitter(text: &str) -> Box<dyn Emitter> {
    JsonFormat::new(false).emitter(text)
}

/// Texto JSON a partir dos eventos de qualquer emissor: compacto, ou `pretty`.
pub fn printer(pretty: bool) -> Box<dyn Printer> {
    JsonFormat::new(pretty).printer()
}

/// O JSON: [`JsonEmitter`] lê, [`JsonPrinter`] escreve; dado de fio, chave repetida substitui a anterior.
pub struct JsonFormat {
    pretty: bool,
}

impl JsonFormat {
    /// `pretty`: indentado de dois, um membro ou item por linha; senão compacto.
    pub fn new(pretty: bool) -> Self {
        Self { pretty }
    }
}

impl Format for JsonFormat {
    fn name(&self) -> &'static str {
        "json"
    }

    fn policy(&self) -> Policy {
        Policy::Wire
    }

    fn repeated(&self) -> Repeated {
        Repeated::Replace
    }

    fn emitter(&self, text: &str) -> Box<dyn Emitter> {
        Box::new(JsonEmitter {
            source: text.chars().collect(),
        })
    }

    fn printer(&self) -> Box<dyn Printer> {
        Box::new(JsonPrinter::new(self.pretty))
    }
}

/// O texto JSON como eventos de documento, por descida recursiva: um valor e nada além de espaço depois dele. Sem
/// validação exaustiva: payloads internos e curtos. Os erros dão a posição.
struct JsonEmitter {
    source: Vec<char>,
}

impl Emitter for JsonEmitter {
    fn emit(&self, processor: &mut dyn Processor) -> Result<()> {
        let mut reader = Reader {
            source: &self.source,
            pos: 0,
            processor,
        };
        reader.skip_whitespace();
        if reader.pos >= reader.source.len() {
            return Ok(());
        }
        reader.value()?;
        reader.skip_whitespace();
        if reader.pos < reader.source.len() {
            return Err(reader.error(ErrorKey::JsonUnexpectedContent));
        }
        Ok(())
    }
}

struct Reader<'a> {
    source: &'a [char],
    pos: usize,
    processor: &'a mut dyn Processor,
}

impl Reader<'_> {
    fn error(&self, key: ErrorKey) -> SerializerError {
        SerializerError::invalid(key, &[self.pos.to_string().into()])
    }

    fn peek(&self) -> Option<char> {
        self.source.get(self.pos).copied()
    }

    fn skip_whitespace(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.pos += 1;
        }
    }

    fn value(&mut self) -> Result<()> {
        self.skip_whitespace();
        match self.peek() {
            None => Err(self.error(ErrorKey::JsonUnexpectedContent)),
            Some('{') => self.object(),
            Some('[') => self.array(),
            Some('"') => {
                let text = self.string()?;
                self.processor.scalar(&Node::Text(text));
                Ok(())
            }
            Some('t' | 'f') => self.boolean(),
            Some('n') => self.nothing(),
            Some(_) => self.number(),
        }
    }

    fn object(&mut self) -> Result<()> {
        self.processor.start_map();
        self.pos += 1;
        self.skip_whitespace();
        if self.peek() == Some('}') {
            self.pos += 1;
            self.processor.end_map();
            return Ok(());
        }
        loop {
            self.skip_whitespace();
            let key = self.string()?;
            self.processor.key(&key);
            self.skip_whitespace();
            self.expect(':')?;
            self.value()?;
            if self.closes('}')? {
                break;
            }
        }
        self.processor.end_map();
        Ok(())
    }

    fn array(&mut self) -> Result<()> {
        self.processor.start_list();
        self.pos += 1;
        self.skip_whitespace();
        if self.peek() == Some(']') {
            self.pos += 1;
            self.processor.end_list();
            return Ok(());
        }
        loop {
            self.value()?;
            if self.closes(']')? {
                break;
            }
        }
        self.processor.end_list();
        Ok(())
    }

    /// Depois de um membro ou item: `true` no fecho, `false` na vírgula.
    fn closes(&mut self, closing: char) -> Result<bool> {
        self.skip_whitespace();
        let next = self.peek();
        self.pos += 1;
        match next {
            Some(c) if c == closing => Ok(true),
            Some(',') => Ok(false),
            _ => Err(self.error(if closing == '}' {
                ErrorKey::JsonExpectedCommaOrBrace
            } else {
                ErrorKey::JsonExpectedCommaOrBracket
            })),
        }
    }

    fn expect(&mut self, expected: char) -> Result<()> {
        self.skip_whitespace();
        let actual = self.peek();
        self.pos += 1;
        if actual == Some(expected) {
            return Ok(());
        }
        Err(SerializerError::invalid(
            ErrorKey::JsonExpectedChar,
            &[
                Value::from(expected.to_string()),
                self.pos.to_string().into(),
            ],
        ))
    }

    fn string(&mut self) -> Result<String> {
        self.expect('"')?;
        let mut text = String::new();
        loop {
            let Some(c) = self.peek() else {
                return Err(self.error(ErrorKey::JsonUnexpectedContent));
            };
            self.pos += 1;
            match c {
                '"' => return Ok(text),
                '\\' => text.push(self.escape()?),
                other => text.push(other),
            }
        }
    }

    fn escape(&mut self) -> Result<char> {
        let Some(code) = self.peek() else {
            return Err(self.error(ErrorKey::JsonUnexpectedContent));
        };
        self.pos += 1;
        Ok(match code {
            '"' => '"',
            '\\' => '\\',
            '/' => '/',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'b' => '\u{8}',
            'f' => '\u{c}',
            'u' => self.unicode()?,
            other => {
                return Err(SerializerError::invalid(
                    ErrorKey::JsonInvalidEscape,
                    &[other.to_string().into()],
                ));
            }
        })
    }

    fn hex4(&mut self) -> Result<u32> {
        let digits: String = self.source.iter().skip(self.pos).take(4).collect();
        let value = (digits.chars().count() == 4)
            .then(|| u32::from_str_radix(&digits, 16).ok())
            .flatten()
            .ok_or_else(|| self.error(ErrorKey::JsonInvalidLiteral))?;
        self.pos += 4;
        Ok(value)
    }

    /// O `\uXXXX`, juntando o par substituto (`😀`); um solto vira `U+FFFD`.
    fn unicode(&mut self) -> Result<char> {
        let first = self.hex4()?;
        if (0xD800..0xDC00).contains(&first)
            && self.peek() == Some('\\')
            && self.source.get(self.pos + 1) == Some(&'u')
        {
            let saved = self.pos;
            self.pos += 2;
            let second = self.hex4()?;
            if (0xDC00..0xE000).contains(&second) {
                let code = 0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00);
                return Ok(char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER));
            }
            self.pos = saved;
        }
        Ok(char::from_u32(first).unwrap_or(char::REPLACEMENT_CHARACTER))
    }

    fn boolean(&mut self) -> Result<()> {
        let value = if self.starts_with("true") {
            true
        } else if self.starts_with("false") {
            false
        } else {
            return Err(self.error(ErrorKey::JsonInvalidLiteral));
        };
        self.pos += if value { 4 } else { 5 };
        self.processor.scalar(&Node::Bool(value));
        Ok(())
    }

    fn nothing(&mut self) -> Result<()> {
        if !self.starts_with("null") {
            return Err(self.error(ErrorKey::JsonInvalidLiteral));
        }
        self.pos += 4;
        self.processor.scalar(&Node::Null);
        Ok(())
    }

    fn starts_with(&self, word: &str) -> bool {
        word.chars()
            .enumerate()
            .all(|(i, c)| self.source.get(self.pos + i) == Some(&c))
    }

    fn number(&mut self) -> Result<()> {
        let start = self.pos;
        while self.peek().is_some_and(|c| "-+.eE0123456789".contains(c)) {
            self.pos += 1;
        }
        let text: String = self.source[start..self.pos].iter().collect();
        let integral = !text.contains(['.', 'e', 'E']);
        let node = if integral
            && text
                .trim_start_matches(['-', '+'])
                .chars()
                .all(|c| c.is_ascii_digit())
            && text.chars().any(|c| c.is_ascii_digit())
        {
            Node::integer(text.trim_start_matches('+'))
        } else {
            match text.parse::<f64>() {
                Ok(value) => Node::Float(value),
                Err(_) => {
                    self.pos = start;
                    return Err(self.error(ErrorKey::JsonInvalidLiteral));
                }
            }
        };
        self.processor.scalar(&node);
        Ok(())
    }
}

/// Eventos de documento como texto JSON: compacto, ou `pretty` (indentado de dois, um membro ou item por linha,
/// `"chave": valor`, vazios como `{}` e `[]`).
struct JsonPrinter {
    text: String,
    pretty: bool,
    /// Quantos membros ou itens cada contêiner aberto recebeu até agora.
    counts: Vec<usize>,
    /// Acabou de escrever uma chave: o valor segue na mesma linha.
    after_key: bool,
}

impl JsonPrinter {
    fn new(pretty: bool) -> Self {
        Self {
            text: String::new(),
            pretty,
            counts: Vec::new(),
            after_key: false,
        }
    }

    fn open(&mut self, bracket: char) {
        self.position();
        self.text.push(bracket);
        self.counts.push(0);
    }

    fn close(&mut self, bracket: char) {
        let count = self.counts.pop().unwrap_or(0);
        if count > 0 {
            self.new_line();
        }
        self.text.push(bracket);
    }

    /// Onde vai um valor: depois da chave, ou como próximo item de lista.
    fn position(&mut self) {
        if self.after_key {
            self.after_key = false;
        } else if !self.counts.is_empty() {
            self.next();
        }
    }

    /// O separador e a linha antes do próximo membro ou item do contêiner aberto.
    fn next(&mut self) {
        if let Some(count) = self.counts.last_mut() {
            if *count > 0 {
                self.text.push(',');
            }
            *count += 1;
        }
        self.new_line();
    }

    fn new_line(&mut self) {
        if self.pretty {
            self.text.push('\n');
            self.text.push_str(&"  ".repeat(self.counts.len()));
        }
    }

    fn string(&mut self, value: &str) {
        self.text.push('"');
        for c in value.chars() {
            match c {
                '"' => self.text.push_str("\\\""),
                '\\' => self.text.push_str("\\\\"),
                '\n' => self.text.push_str("\\n"),
                '\r' => self.text.push_str("\\r"),
                '\t' => self.text.push_str("\\t"),
                c if c < ' ' => self.text.push_str(&format!("\\u{:04x}", u32::from(c))),
                c => self.text.push(c),
            }
        }
        self.text.push('"');
    }
}

impl Processor for JsonPrinter {
    fn start_map(&mut self) {
        self.open('{');
    }

    fn key(&mut self, name: &str) {
        self.next();
        self.string(name);
        self.text.push_str(if self.pretty { ": " } else { ":" });
        self.after_key = true;
    }

    fn end_map(&mut self) {
        self.close('}');
    }

    fn start_list(&mut self) {
        self.open('[');
    }

    fn end_list(&mut self) {
        self.close(']');
    }

    fn scalar(&mut self, value: &Node) {
        self.position();
        match value {
            Node::Text(text) => self.string(text),
            Node::Float(number) if !number.is_finite() => self.text.push_str("null"),
            Node::Float(number) => self.text.push_str(&float_text(*number)),
            Node::Null => self.text.push_str("null"),
            other => self.text.push_str(&other.scalar_text().unwrap_or_default()),
        }
    }
}

impl Printer for JsonPrinter {
    fn text(&self) -> String {
        self.text.clone()
    }
}

/// O valor como o diff o mostra: escalar pelo texto, `null`, contêiner em JSON compacto.
fn shown(node: &Node) -> String {
    match node {
        Node::Null => "null".to_owned(),
        Node::List(_) | Node::Map(_) => write(node).unwrap_or_default(),
        scalar => scalar.scalar_text().unwrap_or_default(),
    }
}

/// O que mudou de `before` para `after`, componente por componente (`EntityDiff`): " [NEW] valor" quando não havia
/// anterior, " (no changes)" quando nada mudou, uma linha `chave: antes → depois` por componente que mudou (em ordem
/// alfabética), ou " (diff unavailable: ...)" quando o valor não é um objeto.
pub fn entity_diff<T: ToJson + ?Sized>(before: Option<&T>, after: &T) -> String {
    let after = after.to_json();
    let Some(before) = before else {
        return format!(" [NEW] {}", shown(&after));
    };
    let (before, after) = match (before.to_json(), after) {
        (Node::Map(before), Node::Map(after)) => (before, after),
        (Node::Map(_), other) | (other, _) => {
            return format!(" (diff unavailable: not an object: {})", other.type_name());
        }
    };
    let keys: BTreeSet<&str> = before.keys().chain(after.keys()).collect();
    let mut changes = String::new();
    for key in keys {
        let old = before.get(key).unwrap_or(&Node::Null);
        let new = after.get(key).unwrap_or(&Node::Null);
        if old != new {
            changes.push_str(&format!("\n  {key}: {} → {}", shown(old), shown(new)));
        }
    }
    if changes.is_empty() {
        " (no changes)".to_owned()
    } else {
        changes
    }
}

#[cfg(test)]
mod tests;
