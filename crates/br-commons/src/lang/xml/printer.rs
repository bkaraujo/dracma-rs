//! Eventos de documento como XML, o inverso do emissor: o documento é o elemento raiz; uma chave vira elemento filho (nunca
//! atributo); uma lista sob uma chave repete esse elemento, qualquer outra lista vira filhos `item`; `null` e mapa vazio são
//! elemento vazio. A marca de abertura só é fechada quando chega o primeiro filho ou o fim, que é quando se sabe se está
//! vazio. Indentado por `indent`, ou em uma linha.

use crate::locale::ErrorKey;
use crate::serializer::error::SerializerError;
use crate::serializer::{Node, Printer, Processor};

/// Elemento de cada item de uma lista que não está sob uma chave.
const ITEM: &str = "item";

/// Um elemento aberto, ou uma lista sob uma chave, que não escreve elemento próprio: os itens repetem a chave dentro do
/// elemento ao redor (`owner`, o índice dele na pilha).
struct Open {
    name: Option<String>,
    owner: usize,
    depth: usize,
    map: bool,
    items: String,
    started: bool,
    key: Option<String>,
}

pub(super) struct XmlPrinter {
    xml: String,
    root: String,
    indent: String,
    open: Vec<Open>,
    failure: Option<SerializerError>,
}

impl XmlPrinter {
    /// `root`: o nome do elemento raiz; `indent`: por nível, vazio para uma linha.
    pub(super) fn new(root: &str, indent: &str) -> Self {
        Self {
            xml: String::new(),
            root: root.to_owned(),
            indent: indent.to_owned(),
            open: Vec::new(),
            failure: None,
        }
    }

    fn fail(&mut self, error: SerializerError) {
        if self.failure.is_none() {
            self.failure = Some(error);
        }
    }

    /// A marca de abertura de um elemento novo, deixada aberta: `>` ou `/>` vem com o primeiro filho ou o fim.
    fn start(&mut self, map: bool) -> Open {
        let name = self.place();
        self.xml.push('<');
        self.xml.push_str(&name);
        let depth = self
            .open
            .last()
            .map_or(0, |parent| self.open[parent.owner].depth + 1);
        Open {
            name: Some(name),
            owner: self.open.len(),
            depth,
            map,
            items: ITEM.to_owned(),
            started: false,
            key: None,
        }
    }

    fn end(&mut self, element: &Open) {
        if !element.started {
            self.xml.push_str("/>");
            return;
        }
        self.new_line(element.depth);
        self.xml.push_str("</");
        self.xml
            .push_str(element.name.as_deref().unwrap_or_default());
        self.xml.push('>');
    }

    /// O nome do próximo elemento, conferido, e o lugar dele: uma linha nova dentro do elemento ao redor.
    fn place(&mut self) -> String {
        let Some(parent) = self.open.last_mut() else {
            let root = self.root.clone();
            return self.checked(&root);
        };
        let raw = if parent.map {
            parent.key.take().unwrap_or_default()
        } else {
            parent.items.clone()
        };
        let owner = parent.owner;
        let name = self.checked(&raw);
        if !self.open[owner].started {
            self.xml.push('>');
        }
        self.open[owner].started = true;
        let depth = self.open[owner].depth + 1;
        self.new_line(depth);
        name
    }

    fn new_line(&mut self, depth: usize) {
        if !self.indent.is_empty() {
            self.xml.push('\n');
            self.xml.push_str(&self.indent.repeat(depth));
        }
    }

    /// Nome XML 1.0 sem prefixo de namespace: letra ou `_`, depois letras, dígitos, `-`, `_` e `.`.
    fn checked(&mut self, name: &str) -> String {
        let mut chars = name.chars();
        let valid = chars.next().is_some_and(|c| c.is_alphabetic() || c == '_')
            && chars.all(|c| c.is_alphanumeric() || c == '-' || c == '_' || c == '.');
        if !valid {
            self.fail(SerializerError::invalid(
                ErrorKey::XmlInvalidName,
                &[name.into()],
            ));
        }
        name.to_owned()
    }

    fn text(&mut self, text: &str) {
        for c in text.chars() {
            match c {
                '&' => self.xml.push_str("&amp;"),
                '<' => self.xml.push_str("&lt;"),
                '>' => self.xml.push_str("&gt;"),
                // Como referência: um literal seria normalizado para `\n` na leitura.
                '\r' => self.xml.push_str("&#13;"),
                c if (c < ' ' && c != '\t' && c != '\n') || c == '\u{fffe}' || c == '\u{ffff}' => {
                    // O XML 1.0 não tem representação para estes, nem como referência de caractere.
                    self.fail(SerializerError::invalid(
                        ErrorKey::XmlInvalidChar,
                        &[format!("U+{:04X}", u32::from(c)).into()],
                    ));
                }
                c => self.xml.push(c),
            }
        }
    }
}

impl Processor for XmlPrinter {
    fn start_map(&mut self) {
        let element = self.start(true);
        self.open.push(element);
    }

    fn key(&mut self, name: &str) {
        if let Some(open) = self.open.last_mut() {
            open.key = Some(name.to_owned());
        }
    }

    fn end_map(&mut self) {
        if let Some(element) = self.open.pop() {
            self.end(&element);
        }
    }

    fn start_list(&mut self) {
        let list = match self.open.last_mut() {
            Some(parent) if parent.map => {
                let items = parent.key.take().unwrap_or_default();
                let owner = self.open.len() - 1;
                let depth = self.open[owner].depth;
                Open {
                    name: None,
                    owner,
                    depth,
                    map: false,
                    items,
                    started: false,
                    key: None,
                }
            }
            _ => self.start(false),
        };
        self.open.push(list);
    }

    fn end_list(&mut self) {
        if let Some(list) = self.open.pop()
            && list.name.is_some()
        {
            self.end(&list);
        }
    }

    fn scalar(&mut self, value: &Node) {
        let name = self.place();
        let Some(text) = value.scalar_text() else {
            self.xml.push_str(&format!("<{name}/>"));
            return;
        };
        self.xml.push_str(&format!("<{name}>"));
        self.text(&text);
        self.xml.push_str(&format!("</{name}>"));
    }
}

impl Printer for XmlPrinter {
    fn text(&self) -> String {
        self.xml.clone()
    }

    fn failure(&self) -> Option<SerializerError> {
        self.failure.clone()
    }
}
