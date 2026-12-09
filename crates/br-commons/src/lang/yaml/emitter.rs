//! O YAML de arquivos de configuração como eventos de documento, lido sem biblioteca de terceiros, linha a linha: mapas e
//! sequências em bloco (a sequência pode ficar na indentação da chave), coleções de fluxo (`[a, b]`, `{a: 1}`), escalares
//! simples e entre aspas simples ou duplas em uma linha, blocos literal (`|`) e dobrado (`>`), comentários e um `---` inicial.
//! Os escalares seguem o esquema core do YAML 1.2.
//!
//! Recusados, com a linha: âncoras, aliases, tags, diretivas, chaves complexas, escalares em várias linhas, segundo documento,
//! tabulação na indentação, indentação inesperada e chave repetida.

use super::block;
use super::lines::{self, Line};
use super::scalars;
use crate::serializer::error::Result;
use crate::serializer::{Emitter, Node, Processor};
use std::collections::HashSet;

/// O texto cru, para emitir quantas vezes se queira.
pub(super) struct YamlEmitter {
    raw: Vec<String>,
}

impl YamlEmitter {
    pub(super) fn new(source: &str) -> Self {
        Self {
            raw: source
                .split('\n')
                .map(|line| line.strip_suffix('\r').unwrap_or(line).to_owned())
                .collect(),
        }
    }
}

impl Emitter for YamlEmitter {
    fn emit(&self, processor: &mut dyn Processor) -> Result<()> {
        let mut reading = Reading {
            raw: &self.raw,
            lines: lines::of(&self.raw)?,
            processor,
            at: 0,
        };
        reading.document()
    }
}

/// Uma leitura do texto: onde está, e quem recebe os eventos.
struct Reading<'a> {
    raw: &'a [String],
    lines: Vec<Line>,
    processor: &'a mut dyn Processor,
    at: usize,
}

fn is_item(text: &str) -> bool {
    text == "-" || text.starts_with("- ")
}

impl Reading<'_> {
    fn document(&mut self) -> Result<()> {
        let Some(first) = self.lines.first() else {
            return Ok(());
        };
        let indent = first.indent;
        self.block(indent)?;
        match self.lines.get(self.at) {
            Some(line) => Err(lines::unexpected(line)),
            None => Ok(()),
        }
    }

    /// O nó cuja primeira linha é a atual: uma sequência, um mapa ou um escalar sozinho na linha.
    fn block(&mut self, indent: usize) -> Result<()> {
        let line = self.lines[self.at].clone();
        if is_item(&line.text) {
            self.sequence(indent)
        } else if scalars::key_end(&line, &line.text)?.is_some() {
            self.mapping(indent)
        } else {
            self.at += 1;
            scalars::inline(&line, &line.text, self.processor)
        }
    }

    fn mapping(&mut self, indent: usize) -> Result<()> {
        self.processor.start_map();
        let mut keys = HashSet::new();
        while self.at < self.lines.len() && !ends(&self.lines[self.at], indent, false)? {
            let line = self.lines[self.at].clone();
            self.entry(&mut keys, &line, indent)?;
        }
        self.processor.end_map();
        Ok(())
    }

    /// Um `chave: valor` de um mapa em `indent`.
    fn entry(&mut self, keys: &mut HashSet<String>, line: &Line, indent: usize) -> Result<()> {
        let Some(end) = scalars::key_end(line, &line.text)? else {
            return Err(lines::unexpected(line));
        };
        let key = scalars::key(line, line.text[..end].trim())?;
        if !keys.insert(key.clone()) {
            return Err(lines::duplicate(line, &key));
        }
        self.processor.key(&key);
        self.at += 1;
        self.value(line, line.text[end + 1..].trim(), indent)
    }

    fn sequence(&mut self, indent: usize) -> Result<()> {
        self.processor.start_list();
        while self.at < self.lines.len() && !ends(&self.lines[self.at], indent, true)? {
            let line = self.lines[self.at].clone();
            self.item(&line, indent)?;
        }
        self.processor.end_list();
        Ok(())
    }

    /// O valor depois do `-`: abaixo dele quando a linha termina ali; senão o resto da linha é lido como uma linha própria,
    /// na sua coluna, de modo que `- name: x` abre um mapa cujas próximas chaves alinham com `name`.
    fn item(&mut self, line: &Line, indent: usize) -> Result<()> {
        let after = &line.text[1..];
        let content = after.trim();
        if content.is_empty() {
            self.at += 1;
            self.below(indent, false)
        } else if block::is_header(content) {
            self.at += 1;
            let text = self.block_scalar(line, content, indent)?;
            self.processor.scalar(&Node::Text(text));
            Ok(())
        } else {
            let blanks = after.chars().count() - after.trim_start().chars().count();
            let column = line.indent + 1 + blanks;
            self.lines[self.at] = Line {
                number: line.number,
                indent: column,
                text: content.to_owned(),
            };
            self.block(column)
        }
    }

    /// O valor de uma chave: na sua linha, um escalar de bloco abaixo dela, ou o nó abaixo dela.
    fn value(&mut self, line: &Line, rest: &str, indent: usize) -> Result<()> {
        if rest.is_empty() {
            self.below(indent, true)
        } else if block::is_header(rest) {
            let text = self.block_scalar(line, rest, indent)?;
            self.processor.scalar(&Node::Text(text));
            Ok(())
        } else {
            scalars::inline(line, rest, self.processor)
        }
    }

    /// O nó indentado abaixo de `indent`; uma chave também aceita uma sequência na própria indentação. Nada: nulo.
    fn below(&mut self, indent: usize, key: bool) -> Result<()> {
        let Some(next) = self.lines.get(self.at) else {
            self.processor.scalar(&Node::Null);
            return Ok(());
        };
        if next.indent > indent {
            let next_indent = next.indent;
            self.block(next_indent)
        } else if key && next.indent == indent && is_item(&next.text) {
            self.sequence(indent)
        } else {
            self.processor.scalar(&Node::Null);
            Ok(())
        }
    }

    /// Um bloco literal ou dobrado: as linhas são lidas cruas e as que ele cobre são puladas.
    fn block_scalar(&mut self, header: &Line, indicator: &str, indent: usize) -> Result<String> {
        let read = block::read(self.raw, header, indicator, indent)?;
        while self.at < self.lines.len() && self.lines[self.at].number <= read.last {
            self.at += 1;
        }
        Ok(read.text)
    }
}

/// Se `line` encerra a coleção em `indent`: é menos indentada, ou é do outro tipo (um item encerra um mapa, uma entrada
/// encerra uma sequência). Mais indentada, está fora de lugar.
fn ends(line: &Line, indent: usize, sequence: bool) -> Result<bool> {
    if line.indent < indent || (line.indent == indent && is_item(&line.text) != sequence) {
        return Ok(true);
    }
    if line.indent > indent {
        return Err(lines::indentation(line));
    }
    Ok(false)
}
