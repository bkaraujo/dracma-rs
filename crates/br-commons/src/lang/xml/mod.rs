//! O formato XML: texto, arquivo ou recurso para a representação comum (lida por
//! [`Serializer`](crate::serializer::Serializer)), qualquer valor para texto e um documento persistido em arquivo. Analisador
//! próprio, sem DTD nem entidades externas. O elemento raiz é o documento; atributos e elementos filhos são chaves, irmãos
//! repetidos uma lista, o texto ao lado deles a chave [`TEXT`]. Valores são texto (política de fio).
//!
//! `Policy::Wire`: o escalar vem cru. Escrever: chave vira elemento (nunca atributo), lista sob uma chave repete o
//! elemento, lista solta vira `<item>`; [`write`] usa a raiz `root`, [`write_root`] escolhe; [`save`] mantém a raiz do arquivo
//! existente, grava indentado com a declaração UTF-8 e tira o documento do cache.

mod emitter;
mod printer;

pub use emitter::TEXT;

use crate::serializer::error::Result;
use crate::serializer::{Document, Emitter, Format, Policy, Printer, Repeated, Serializer, ToJson};
use std::path::Path;
use std::sync::Arc;

/// O elemento raiz quando nenhum é dado e o arquivo não tem um.
pub const ROOT: &str = "root";

const DECLARATION: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n";

/// Lê e valida o texto; texto igual dentro da janela do cache devolve o mesmo documento.
pub fn from_text(text: &str) -> Result<Arc<Document>> {
    XmlFormat::new(ROOT).read_text(text)
}

/// Documento vazio quando o arquivo falta ou não lê; arquivo igual dentro da janela do cache não é lido de novo.
pub fn from_path(path: Option<&Path>) -> Arc<Document> {
    XmlFormat::new(ROOT).read_path(path)
}

/// Serializa qualquer [`ToJson`] sob o elemento raiz `root`, em uma linha.
pub fn write<T: ToJson + ?Sized>(value: &T) -> Result<String> {
    write_root(value, ROOT)
}

/// Como [`write`], sob o elemento raiz `root`.
pub fn write_root<T: ToJson + ?Sized>(value: &T, root: &str) -> Result<String> {
    XmlFormat::new(root).write_node(&value.to_json())
}

/// Grava no arquivo de onde o documento veio, mantendo o nome da raiz; aviso se não veio de arquivo.
pub fn save(document: &dyn Serializer) {
    XmlFormat::new(ROOT).save(document);
}

/// Grava `document` em `path`, mantendo a raiz que o arquivo já tem.
pub fn save_to(document: &dyn Serializer, path: &Path) {
    XmlFormat::new(ROOT).save_to(document, path);
}

/// Os eventos do texto XML: com [`Pipeline`](crate::serializer::Pipeline), em qualquer processador.
pub fn emitter(text: &str) -> Box<dyn Emitter> {
    XmlFormat::new(ROOT).emitter(text)
}

/// XML a partir dos eventos de qualquer emissor, sob o elemento `root`.
pub fn printer(root: &str) -> Box<dyn Printer> {
    XmlFormat::new(root).printer()
}

/// O XML: leitura pelo analisador próprio, escrita sob o elemento `root`; dado de fio, irmãos repetidos viram lista.
pub struct XmlFormat {
    root: String,
    indent: String,
}

impl XmlFormat {
    /// O formato que escreve sob `root`, em uma linha.
    pub fn new(root: &str) -> Self {
        Self {
            root: root.to_owned(),
            indent: String::new(),
        }
    }
}

impl Format for XmlFormat {
    fn name(&self) -> &'static str {
        "xml"
    }

    fn policy(&self) -> Policy {
        Policy::Wire
    }

    fn repeated(&self) -> Repeated {
        Repeated::Collect
    }

    fn emitter(&self, text: &str) -> Box<dyn Emitter> {
        Box::new(emitter::XmlEmitter::new(text))
    }

    fn printer(&self) -> Box<dyn Printer> {
        Box::new(printer::XmlPrinter::new(&self.root, &self.indent))
    }

    /// O arquivo mantém o elemento raiz que tem; indentado, com a declaração.
    fn save_to(&self, document: &dyn Serializer, path: &Path) {
        let existing = std::fs::read_to_string(path)
            .ok()
            .and_then(|text| emitter::root_name(&text));
        let format = XmlFormat {
            root: existing.unwrap_or_else(|| self.root.clone()),
            indent: "  ".to_owned(),
        };
        format.save_file(document, path);
    }

    fn file(&self, text: String, _path: &Path) -> String {
        format!("{DECLARATION}{text}\n")
    }
}

#[cfg(test)]
mod tests;
