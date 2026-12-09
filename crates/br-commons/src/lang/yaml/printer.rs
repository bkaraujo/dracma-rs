//! Eventos de documento como YAML em bloco que o [`YamlEmitter`](super::emitter::YamlEmitter) lê de volta como o mesmo
//! documento: mapas e sequências indentados de dois, uma coleção dentro de um item começando na linha do `-`, vazias como
//! `{}` e `[]`, texto simples quando volta como o mesmo texto, senão entre aspas duplas. Uma coleção só é escrita quando chega
//! a primeira entrada ou o fim, que é quando se sabe se está vazia.

use super::scalars;
use crate::serializer::node::float_text;
use crate::serializer::{Node, Printer, Processor};

const INDENT: &str = "  ";

/// Onde um valor vai: o próprio documento, depois de `chave:` na linha, ou como item de uma sequência.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    Root,
    Key,
    Item,
}

/// Um lugar e a indentação da sua linha.
#[derive(Clone)]
struct Slot {
    place: Place,
    indent: String,
}

/// Uma coleção aberta: o lugar que ocupa no pai, e a indentação dos filhos quando já tem um.
struct Open {
    map: bool,
    slot: Slot,
    children: Option<String>,
    key: Option<Slot>,
}

pub(super) struct YamlPrinter {
    yaml: String,
    open: Vec<Open>,
    /// O que começa a próxima linha no lugar da indentação: o `- ` do item em que uma coleção começa.
    lead: Option<String>,
}

impl YamlPrinter {
    pub(super) fn new() -> Self {
        Self {
            yaml: String::new(),
            open: Vec::new(),
            lead: None,
        }
    }

    fn push(&mut self, map: bool) {
        let slot = self.slot();
        self.open.push(Open {
            map,
            slot,
            children: None,
            key: None,
        });
    }

    /// O lugar do próximo valor, tirado da coleção aberta.
    fn slot(&mut self) -> Slot {
        let root = Slot {
            place: Place::Root,
            indent: String::new(),
        };
        let Some(last) = self.open.len().checked_sub(1) else {
            return root;
        };
        if !self.open[last].map {
            return Slot {
                place: Place::Item,
                indent: self.children(last),
            };
        }
        self.open[last].key.take().unwrap_or(root)
    }

    /// A indentação dos filhos da coleção `at`; o primeiro também escreve onde a coleção começa.
    fn children(&mut self, at: usize) -> String {
        if let Some(children) = &self.open[at].children {
            return children.clone();
        }
        let slot = self.open[at].slot.clone();
        let indent = match slot.place {
            Place::Root => String::new(),
            Place::Key => {
                self.yaml.push('\n');
                format!("{}{INDENT}", slot.indent)
            }
            Place::Item => {
                self.lead = Some(format!("{}- ", slot.indent));
                format!("{}{INDENT}", slot.indent)
            }
        };
        self.open[at].children = Some(indent.clone());
        indent
    }

    /// Uma coleção vazia é escrita onde está, como `{}` ou `[]`.
    fn close(&mut self, empty: &str) {
        if let Some(collection) = self.open.pop()
            && collection.children.is_none()
        {
            self.write(&collection.slot, empty);
        }
    }

    fn write(&mut self, slot: &Slot, text: &str) {
        match slot.place {
            Place::Root => {
                self.yaml.push_str(text);
                self.yaml.push('\n');
            }
            Place::Key => {
                self.yaml.push(' ');
                self.yaml.push_str(text);
                self.yaml.push('\n');
            }
            Place::Item => {
                self.line(&slot.indent);
                self.yaml.push_str("- ");
                self.yaml.push_str(text);
                self.yaml.push('\n');
            }
        }
    }

    /// O começo de uma linha em `indent`, ou o `- ` pendente de um item.
    fn line(&mut self, indent: &str) {
        let start = self.lead.take();
        self.yaml.push_str(start.as_deref().unwrap_or(indent));
    }
}

impl Processor for YamlPrinter {
    fn start_map(&mut self) {
        self.push(true);
    }

    fn key(&mut self, name: &str) {
        let Some(at) = self.open.len().checked_sub(1) else {
            return;
        };
        let indent = self.children(at);
        self.line(&indent);
        self.yaml.push_str(&text(name));
        self.yaml.push(':');
        self.open[at].key = Some(Slot {
            place: Place::Key,
            indent,
        });
    }

    fn end_map(&mut self) {
        self.close("{}");
    }

    fn start_list(&mut self) {
        self.push(false);
    }

    fn end_list(&mut self) {
        self.close("[]");
    }

    fn scalar(&mut self, value: &Node) {
        let slot = self.slot();
        self.write(&slot, &form(value));
    }
}

impl Printer for YamlPrinter {
    fn text(&self) -> String {
        self.yaml.clone()
    }
}

/// Como um escalar é escrito.
fn form(value: &Node) -> String {
    match value {
        Node::Null => "null".to_owned(),
        Node::Float(number) if number.is_nan() => ".nan".to_owned(),
        Node::Float(number) if number.is_infinite() => {
            if *number > 0.0 { ".inf" } else { "-.inf" }.to_owned()
        }
        Node::Float(number) => float_text(*number),
        Node::Text(value) => text(value),
        other => other.scalar_text().unwrap_or_default(),
    }
}

/// Texto que continua simples: sem indicador no começo, sem `": "`, sem `" #"`, sem espaço nas pontas.
fn is_plain(text: &str) -> bool {
    let mut chars = text.chars();
    let first = chars
        .next()
        .is_some_and(|c| c.is_alphanumeric() || "_./\\(".contains(c));
    first
        && chars.all(|c| c.is_alphanumeric() || "_./\\()+=@:;$%^ ~-".contains(c))
        && text == text.trim()
        && !text.contains(": ")
        && !text.ends_with(':')
        && matches!(scalars::resolve(text), Node::Text(_))
}

fn text(text: &str) -> String {
    if is_plain(text) {
        text.to_owned()
    } else {
        quoted(text)
    }
}

fn quoted(text: &str) -> String {
    let mut quoted = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\t' => quoted.push_str("\\t"),
            '\r' => quoted.push_str("\\r"),
            c if c < ' ' || c == '\u{7f}' => quoted.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    quoted
}
