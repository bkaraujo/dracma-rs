//! O formato YAML, tipicamente de configuração: arquivo, texto ou mapa para a representação comum (lida por
//! [`Serializer`](crate::serializer::Serializer)), e um documento criado ou editado por
//! [`builder`](crate::serializer::builder) persistido em arquivo.
//!
//! É um subconjunto escrito à mão (a `std` não tem YAML): ver [`emitter`] para o que é lido e o que é recusado, sempre com
//! o número da linha. Escalares seguem o esquema core do YAML 1.2.
//!
//! [`emitter`]: fn@emitter

mod block;
mod emitter;
mod escapes;
mod flow;
mod lines;
mod printer;
mod scalars;

use crate::locale::{ErrorKey, Errors};
use crate::serializer::error::{Result, SerializerError};
use crate::serializer::{
    Document, Emitter, Format, Map, Node, Policy, Printer, Repeated, Serializer,
};
use std::path::Path;
use std::sync::Arc;

/// Documento vazio quando o arquivo falta ou não lê; arquivo igual dentro da janela do cache não é lido de novo.
pub fn from_path(path: Option<&Path>) -> Arc<Document> {
    YamlFormat.read_path(path)
}

/// Lê e valida o texto (o que um recurso embutido, `include_str!`, era no Java); a raiz precisa ser um mapa.
pub fn from_text(text: &str) -> Result<Arc<Document>> {
    YamlFormat.read_text(text)
}

/// Um documento de configuração sobre `map`.
pub fn from_map(map: Map) -> Arc<Document> {
    YamlFormat.read_map(map)
}

/// Um documento de configuração vazio.
pub fn from_empty() -> Arc<Document> {
    from_map(Map::new())
}

/// Grava no arquivo de onde o documento veio; aviso se não veio de arquivo.
pub fn save(document: &dyn Serializer) {
    YamlFormat.save(document);
}

/// Grava `document` em `path`.
pub fn save_to(document: &dyn Serializer, path: &Path) {
    YamlFormat.save_to(document, path);
}

/// Os eventos do texto YAML: com [`Pipeline`](crate::serializer::Pipeline), em qualquer processador.
pub fn emitter(text: &str) -> Box<dyn Emitter> {
    YamlFormat.emitter(text)
}

/// YAML em bloco a partir dos eventos de qualquer emissor.
pub fn printer() -> Box<dyn Printer> {
    YamlFormat.printer()
}

/// Escreve qualquer [`ToJson`](crate::serializer::ToJson) como YAML em bloco.
pub fn write<T: crate::serializer::ToJson + ?Sized>(value: &T) -> Result<String> {
    YamlFormat.write_node(&value.to_json())
}

/// O YAML de configuração: a raiz de um documento precisa ser um mapa (ou nada); qualquer outra não é configuração.
pub struct YamlFormat;

impl Format for YamlFormat {
    fn name(&self) -> &'static str {
        "yaml"
    }

    fn policy(&self) -> Policy {
        Policy::Config
    }

    fn repeated(&self) -> Repeated {
        Repeated::Replace
    }

    fn emitter(&self, text: &str) -> Box<dyn Emitter> {
        Box::new(emitter::YamlEmitter::new(text))
    }

    fn printer(&self) -> Box<dyn Printer> {
        Box::new(printer::YamlPrinter::new())
    }

    fn checked(&self, tree: Option<Node>, source: Option<&Path>) -> Result<Option<Node>> {
        match tree {
            Some(Node::Map(_)) | None => Ok(tree),
            Some(other) => {
                let shown = source.map_or_else(
                    || {
                        Errors::message(ErrorKey::YamlResource, &[])
                            .value()
                            .to_owned()
                    },
                    |path| path.display().to_string(),
                );
                Err(SerializerError::invalid(
                    ErrorKey::YamlRootNotMap,
                    &[shown.as_str().into(), other.type_name().into()],
                ))
            }
        }
    }
}

#[cfg(test)]
mod tests;
