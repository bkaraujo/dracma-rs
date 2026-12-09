//! XML como eventos de documento, lido por um analisador próprio (a `std` não tem XML; no Java era StAX). Sem DTD nem
//! entidades externas: um `<!DOCTYPE>` é pulado sem ser processado e só as cinco entidades predefinidas e as referências
//! numéricas valem (qualquer outra, como `&x;`, é erro), o que fecha o XXE.
//!
//! O elemento raiz é o documento (o nome dele se perde); atributos e elementos filhos são chaves, enviados em ordem, de modo
//! que irmãos repetidos chegam como a mesma chave de novo (a árvore os junta, `Repeated::Collect`); prefixos de namespace
//! (`a:doc`, `b:id`) e declarações `xmlns` somem; o texto ao lado de atributos ou filhos é a chave [`TEXT`], o espaço de
//! layout entre filhos cai (sem filhos, só atributos, o texto fica como está); um elemento sem nada é `null`. Valores são sempre texto.

use crate::locale::ErrorKey;
use crate::serializer::error::{Result, SerializerError};
use crate::serializer::{Emitter, Node, Processor};
use std::collections::HashSet;

/// Chave do texto de um elemento que também tem atributos ou filhos.
pub const TEXT: &str = "value";

const MAX_DEPTH: usize = 512;

/// O texto XML, para emitir quantas vezes se queira.
pub(super) struct XmlEmitter {
    source: String,
}

impl XmlEmitter {
    pub(super) fn new(source: &str) -> Self {
        Self {
            source: source.to_owned(),
        }
    }
}

impl Emitter for XmlEmitter {
    fn emit(&self, processor: &mut dyn Processor) -> Result<()> {
        let mut parser = Parser {
            source: &self.source,
            pos: 0,
        };
        parser.skip_prolog()?;
        parser.element(processor, None, 0)?;
        parser.epilog()
    }
}

/// O nome do elemento raiz do texto, sem prefixo; `None` se faltar ou não ler (mantido ao reescrever o arquivo).
pub(super) fn root_name(source: &str) -> Option<String> {
    let mut parser = Parser { source, pos: 0 };
    parser.skip_prolog().ok()?;
    parser.pos += 1;
    parser.name().ok().map(|name| local(name).to_owned())
}

/// Um elemento sendo lido: o mapa dele abre no primeiro atributo ou filho.
struct Element {
    map: bool,
    /// Se tem elemento filho (atributos não contam): só então o texto é aparado.
    nested: bool,
    text: String,
}

impl Element {
    /// O processador, pronto para o valor do filho `name`.
    fn child(&mut self, processor: &mut dyn Processor, name: &str) {
        if !self.map {
            processor.start_map();
            self.map = true;
        }
        processor.key(name);
    }

    fn end(mut self, processor: &mut dyn Processor) {
        if !self.map {
            processor.scalar(&if self.text.is_empty() {
                Node::Null
            } else {
                Node::Text(self.text)
            });
            return;
        }
        // O espaço entre filhos é layout, não conteúdo; ao lado só de atributos o texto fica como está (`xml:space`).
        let text = if self.nested {
            self.text.trim().to_owned()
        } else {
            self.text.clone()
        };
        if !text.is_empty() {
            self.child(processor, TEXT);
            processor.scalar(&Node::Text(text));
        }
        processor.end_map();
    }
}

fn local(name: &str) -> &str {
    name.split_once(':').map_or(name, |(_, local)| local)
}

fn is_name_start(c: char) -> bool {
    c.is_alphabetic() || c == '_' || c == ':'
}

fn is_name_char(c: char) -> bool {
    is_name_start(c) || c.is_alphanumeric() || c == '-' || c == '.' || c == '\u{b7}'
}

struct Parser<'a> {
    source: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn rest(&self) -> &'a str {
        &self.source[self.pos..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn starts(&self, prefix: &str) -> bool {
        self.rest().starts_with(prefix)
    }

    fn fail(&self, detail: &str) -> SerializerError {
        let before = &self.source[..self.pos.min(self.source.len())];
        let line = before.matches('\n').count() + 1;
        let column = before
            .rsplit('\n')
            .next()
            .map_or(1, |last| last.chars().count() + 1);
        SerializerError::invalid(
            ErrorKey::XmlMalformed,
            &[
                line.to_string().into(),
                column.to_string().into(),
                detail.into(),
            ],
        )
    }

    fn skip_whitespace(&mut self) {
        let trimmed = self.rest().trim_start_matches([' ', '\t', '\r', '\n']);
        self.pos = self.source.len() - trimmed.len();
    }

    /// Avança até depois de `end`.
    fn skip_past(&mut self, end: &str, what: &str) -> Result<()> {
        match self.rest().find(end) {
            Some(at) => {
                self.pos += at + end.len();
                Ok(())
            }
            None => {
                self.pos = self.source.len();
                Err(self.fail(&format!("{what} is not terminated")))
            }
        }
    }

    /// Pula o prólogo (declaração, comentários, instruções, DOCTYPE); para em `<` do elemento raiz.
    fn skip_prolog(&mut self) -> Result<()> {
        loop {
            self.skip_whitespace();
            if self.starts("<?") {
                self.skip_past("?>", "The processing instruction")?;
            } else if self.starts("<!--") {
                self.skip_past("-->", "The comment")?;
            } else if self.starts("<!DOCTYPE") {
                self.doctype()?;
            } else if self.peek() == Some('<')
                && self.rest()[1..].chars().next().is_some_and(is_name_start)
            {
                return Ok(());
            } else if self.peek().is_none() {
                return Err(self.fail("Premature end of file."));
            } else {
                return Err(self.fail("Content is not allowed in prolog."));
            }
        }
    }

    /// O DOCTYPE inteiro, inclusive o subconjunto interno entre colchetes, sem processar nada dele.
    fn doctype(&mut self) -> Result<()> {
        let mut brackets = 0_usize;
        let mut quote = None;
        for (at, c) in self.rest().char_indices() {
            match (quote, c) {
                (Some(q), c) if c == q => quote = None,
                (Some(_), _) => {}
                (None, '"' | '\'') => quote = Some(c),
                (None, '[') => brackets += 1,
                (None, ']') => brackets = brackets.saturating_sub(1),
                (None, '>') if brackets == 0 => {
                    self.pos += at + 1;
                    return Ok(());
                }
                _ => {}
            }
        }
        self.pos = self.source.len();
        Err(self.fail("The DOCTYPE declaration is not terminated"))
    }

    /// Depois do elemento raiz: só comentários, instruções e espaço.
    fn epilog(&mut self) -> Result<()> {
        loop {
            self.skip_whitespace();
            if self.starts("<?") {
                self.skip_past("?>", "The processing instruction")?;
            } else if self.starts("<!--") {
                self.skip_past("-->", "The comment")?;
            } else if self.peek().is_none() {
                return Ok(());
            } else {
                return Err(self.fail("Content is not allowed in trailing section."));
            }
        }
    }

    fn name(&mut self) -> Result<&'a str> {
        let rest = self.rest();
        if !rest.chars().next().is_some_and(is_name_start) {
            return Err(self.fail("The markup is not well-formed: a name was expected"));
        }
        let end = rest.find(|c| !is_name_char(c)).unwrap_or(rest.len());
        self.pos += end;
        Ok(&rest[..end])
    }

    /// De `<` ao fim do elemento. `parent` abre o mapa do pai e a chave do filho; a raiz não tem pai.
    fn element(
        &mut self,
        processor: &mut dyn Processor,
        parent: Option<&mut Element>,
        depth: usize,
    ) -> Result<()> {
        if depth > MAX_DEPTH {
            return Err(self.fail("Elements nested too deeply"));
        }
        self.pos += 1; // <
        let name = self.name()?;
        if let Some(parent) = parent {
            parent.child(processor, local(name));
            parent.nested = true;
        }
        let mut element = Element {
            map: false,
            nested: false,
            text: String::new(),
        };
        if self.attributes(processor, &mut element)? {
            element.end(processor);
            return Ok(());
        }
        self.content(processor, &mut element, name, depth)?;
        element.end(processor);
        Ok(())
    }

    /// Os atributos até `>` (`false`) ou `/>` (`true`, elemento sem conteúdo).
    fn attributes(&mut self, processor: &mut dyn Processor, element: &mut Element) -> Result<bool> {
        let mut seen = HashSet::new();
        loop {
            let before = self.pos;
            self.skip_whitespace();
            if self.starts("/>") {
                self.pos += 2;
                return Ok(true);
            }
            if self.peek() == Some('>') {
                self.pos += 1;
                return Ok(false);
            }
            if self.pos == before {
                return Err(self.fail("White space is required between attributes"));
            }
            let name = self.name()?;
            self.skip_whitespace();
            if self.peek() != Some('=') {
                return Err(self.fail(&format!("Attribute \"{name}\" must be followed by '='")));
            }
            self.pos += 1;
            self.skip_whitespace();
            let value = self.attribute_value()?;
            if !seen.insert(name) {
                return Err(self.fail(&format!("Attribute \"{name}\" was already specified")));
            }
            if name == "xmlns" || name.starts_with("xmlns:") {
                continue;
            }
            element.child(processor, local(name));
            processor.scalar(&Node::Text(value));
        }
    }

    fn attribute_value(&mut self) -> Result<String> {
        let Some(quote @ ('"' | '\'')) = self.peek() else {
            return Err(self.fail("Attribute value must be quoted"));
        };
        self.pos += 1;
        let mut value = String::new();
        loop {
            let Some(c) = self.peek() else {
                return Err(self.fail("The attribute value is not terminated"));
            };
            match c {
                c if c == quote => {
                    self.pos += 1;
                    return Ok(value);
                }
                '<' => {
                    return Err(self.fail("The character '<' is not allowed in attribute values"));
                }
                '&' => value.push(self.entity()?),
                '\n' | '\t' | '\r' => {
                    self.pos += 1;
                    value.push(' ');
                    if c == '\r' && self.peek() == Some('\n') {
                        self.pos += 1;
                    }
                }
                other => {
                    self.pos += other.len_utf8();
                    value.push(other);
                }
            }
        }
    }

    /// A referência a entidade em `&`: as cinco predefinidas ou um caractere numérico.
    fn entity(&mut self) -> Result<char> {
        let rest = self.rest();
        let Some(end) = rest.find(';').filter(|&end| end <= 12) else {
            return Err(self.fail("The entity reference is not terminated"));
        };
        let name = &rest[1..end];
        let character = match name {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => name
                .strip_prefix("#x")
                .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                .or_else(|| name.strip_prefix('#').and_then(|dec| dec.parse().ok()))
                .and_then(char::from_u32)
                .filter(|&c| c == '\t' || c == '\n' || c == '\r' || c >= ' '),
        };
        let Some(character) = character else {
            return Err(self.fail(&format!(
                "The entity \"{name}\" was referenced, but not declared."
            )));
        };
        self.pos += end + 1;
        Ok(character)
    }

    /// O conteúdo até a marca de fim, que precisa fechar `name`.
    fn content(
        &mut self,
        processor: &mut dyn Processor,
        element: &mut Element,
        name: &str,
        depth: usize,
    ) -> Result<()> {
        loop {
            let Some(c) = self.peek() else {
                return Err(self.fail(&format!(
                    "XML document structures must start and end within the same entity (element \"{name}\" is not closed)"
                )));
            };
            if c == '&' {
                let character = self.entity()?;
                element.text.push(character);
            } else if c != '<' {
                let rest = self.rest();
                let end = rest.find(['<', '&']).unwrap_or(rest.len());
                element
                    .text
                    .push_str(&rest[..end].replace("\r\n", "\n").replace('\r', "\n"));
                self.pos += end;
            } else if self.starts("</") {
                return self.end_tag(name);
            } else if self.starts("<!--") {
                self.skip_past("-->", "The comment")?;
            } else if self.starts("<![CDATA[") {
                self.pos += 9;
                let start = self.pos;
                self.skip_past("]]>", "The CDATA section")?;
                element.text.push_str(&self.source[start..self.pos - 3]);
            } else if self.starts("<?") {
                self.skip_past("?>", "The processing instruction")?;
            } else {
                self.element(processor, Some(element), depth + 1)?;
            }
        }
    }

    fn end_tag(&mut self, name: &str) -> Result<()> {
        self.pos += 2;
        let closing = self.name()?;
        self.skip_whitespace();
        if closing != name {
            return Err(self.fail(&format!(
                "The element type \"{name}\" must be terminated by the matching end-tag \"</{name}>\"."
            )));
        }
        if self.peek() != Some('>') {
            return Err(self.fail("The end-tag must end with '>'"));
        }
        self.pos += 1;
        Ok(())
    }
}
