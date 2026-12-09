//! Uma coleção de fluxo em uma linha: `[a, b]`, `{a: 1, b: [x]}`, aninhada, com escalares simples ou entre aspas e vírgula
//! opcional antes do fecho. A chave de um mapa de fluxo é sempre texto.

use super::lines::{self, Line};
use super::scalars;
use crate::serializer::error::Result;
use crate::serializer::{Node, Processor};
use std::collections::HashSet;

/// Envia a coleção, que precisa ocupar o texto todo.
pub(super) fn flow(line: &Line, text: &str, processor: &mut dyn Processor) -> Result<()> {
    let mut flow = Flow { line, text, pos: 0 };
    flow.value(processor)?;
    flow.skip_blanks();
    if flow.pos < text.len() {
        return Err(lines::unexpected(line));
    }
    Ok(())
}

struct Flow<'a> {
    line: &'a Line,
    text: &'a str,
    pos: usize,
}

impl Flow<'_> {
    fn peek(&self) -> Option<char> {
        self.text[self.pos..].chars().next()
    }

    fn value(&mut self, processor: &mut dyn Processor) -> Result<()> {
        self.skip_blanks();
        match self.peek() {
            None => Err(lines::unclosed(self.line)),
            Some('[') => self.sequence(processor),
            Some('{') => self.mapping(processor),
            Some('"' | '\'') => {
                let value = self.quoted()?;
                processor.scalar(&Node::Text(value));
                Ok(())
            }
            Some(_) => {
                let plain = self.plain(",]}")?;
                processor.scalar(&scalars::plain(self.line, &plain)?);
                Ok(())
            }
        }
    }

    fn sequence(&mut self, processor: &mut dyn Processor) -> Result<()> {
        processor.start_list();
        self.pos += 1;
        while !self.closes(']')? {
            self.value(processor)?;
            self.separator(']')?;
        }
        processor.end_list();
        Ok(())
    }

    fn mapping(&mut self, processor: &mut dyn Processor) -> Result<()> {
        processor.start_map();
        let mut keys = HashSet::new();
        self.pos += 1;
        while !self.closes('}')? {
            let key = self.key()?;
            if !keys.insert(key.clone()) {
                return Err(lines::duplicate(self.line, &key));
            }
            processor.key(&key);
            self.value(processor)?;
            self.separator('}')?;
        }
        processor.end_map();
        Ok(())
    }

    /// Uma chave e o seu `:`.
    fn key(&mut self) -> Result<String> {
        self.skip_blanks();
        let key = if matches!(self.peek(), Some('"' | '\'')) {
            self.quoted()?
        } else {
            self.plain(":,}")?
        };
        self.skip_blanks();
        if self.peek() != Some(':') {
            return Err(lines::unexpected(self.line));
        }
        self.pos += 1;
        Ok(key)
    }

    /// Se a coleção termina aqui: o fecho é consumido.
    fn closes(&mut self, closing: char) -> Result<bool> {
        self.skip_blanks();
        match self.peek() {
            None => Err(lines::unclosed(self.line)),
            Some(c) if c == closing => {
                self.pos += 1;
                Ok(true)
            }
            Some(_) => Ok(false),
        }
    }

    /// Depois de um item: a vírgula, ou o fecho, deixado para `closes`.
    fn separator(&mut self, closing: char) -> Result<()> {
        self.skip_blanks();
        match self.peek() {
            None => Err(lines::unclosed(self.line)),
            Some(',') => {
                self.pos += 1;
                Ok(())
            }
            Some(c) if c == closing => Ok(()),
            Some(_) => Err(lines::unexpected(self.line)),
        }
    }

    fn quoted(&mut self) -> Result<String> {
        let (value, end) = scalars::quoted(self.line, self.text, self.pos)?;
        self.pos = end;
        Ok(value)
    }

    /// Texto simples até um de `stops`, sem os espaços em volta.
    fn plain(&mut self, stops: &str) -> Result<String> {
        let start = self.pos;
        while self.peek().is_some_and(|c| !stops.contains(c)) {
            self.pos += self.peek().map_or(1, char::len_utf8);
        }
        let plain = self.text[start..self.pos].trim();
        if plain.is_empty() {
            return Err(lines::unexpected(self.line));
        }
        Ok(plain.to_owned())
    }

    fn skip_blanks(&mut self) {
        while self.peek() == Some(' ') {
            self.pos += 1;
        }
    }
}
