//! Ler, criar e persistir documentos JSON, YAML e XML por uma representação interna comum (`br.commons.serializer`).
//!
//! Os formatos ([`crate::lang`]) só leem e escrevem; a leitura é sempre por [`Serializer`]: consulta por chave
//! pontuada (`server.ports.0.number`), coerção de escalar, estrutura ([`Serializer::subtree`], [`Serializer::list`]) e
//! binding para tipos ([`SerializerExt::as_type`]).
//!
//! Diferenças de propósito em relação ao Java:
//!
//! - Sem reflexão: o binding de tipos é pelas traits [`ToJson`] e [`FromJson`], geradas por [`json_record!`] e
//!   [`json_enum!`]. A árvore é um [`Node`] (nulo, booleano, inteiro, inteiro grande, decimal, texto, lista, mapa
//!   ordenado), não `Map`/`List`/`Object`.
//! - Sem exceções: texto inválido é [`SerializerError`]. Escalar que não converte é registrado (`fatal` em
//!   [`Policy::Config`], `error` em [`Policy::Wire`]) e a leitura devolve `None`.
//! - Não há classpath: um recurso embutido é lido do texto (`include_str!`) por `from_text`.
//! - O cache de documentos (por origem, com janela) é um LRU próprio, [`lru::LruCache`]; parâmetros pelas variáveis
//!   `BR_COMMONS_SERIALIZER_CACHE_TTL_SECONDS` (padrão 60) e `BR_COMMONS_SERIALIZER_CACHE_SIZE` (padrão 256), `<= 0`
//!   desliga. Os valores escalares não são cacheados: já são uma consulta mais barata que o cache.

pub mod bind;
pub mod builder;
pub mod cache;
pub mod document;
pub mod error;
pub mod events;
pub mod format;
pub mod lru;
pub mod node;
pub mod overlay;
pub mod scalars;
pub mod trees;

pub use bind::{FromJson, ToJson};
pub use builder::{DocumentBuilder, Entry};
pub use document::Document;
pub use error::{ErrorKind, Result, SerializerError};
pub use events::{Emitter, NodeEmitter, Pipeline, Printer, Processor, Repeated, TreeProcessor};
pub use format::Format;
pub use node::{Map, Node};
pub use overlay::Overlay;

use crate::strings::{self, ListError};
use crate::tuple::Tuple;
use std::borrow::Cow;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[cfg(test)]
pub(crate) mod testing;
#[cfg(test)]
mod tests;

/// Como o [`Document`] trata um escalar que não converte; escolhida pelo formato.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Policy {
    /// Dado de fio (JSON, XML): texto cru; número inválido é registrado como erro.
    Wire,
    /// Configuração (YAML): texto aparado (`trim`); número inválido é falha catastrófica (`fatal`).
    Config,
}

/// A única API de leitura de um documento, seja qual for o formato de origem. Chave é caminho pontuado; segmento
/// numérico indexa lista.
pub trait Serializer: Send + Sync {
    /// A árvore inteira, imutável.
    fn node(&self) -> &Node;

    /// O arquivo de onde veio; `None` se não veio de arquivo.
    fn source(&self) -> Option<&Path>;

    /// A política de escalares.
    fn policy(&self) -> Policy;

    /// O valor cru em `key`: `None` se ausente (um `Null` existente é `Some`). Ponto de extensão de [`Overlay`].
    fn raw(&self, key: &str) -> Option<Cow<'_, Node>>;

    /// Se o caminho pontuado existe (valor `null` conta).
    fn contains(&self, key: &str) -> bool;

    /// O mapa (ou a lista, sob o próprio nome) no caminho, como documento; `None` se ausente.
    fn subtree(&self, key: &str) -> Option<Arc<dyn Serializer>>;

    /// Cada item da lista no caminho, como documento; vazio (e aviso) se não for lista.
    fn list(&self, key: &str) -> Vec<Arc<dyn Serializer>>;

    /// Documento sem conteúdo: ausente, mapa vazio ou lista vazia.
    fn is_empty(&self) -> bool {
        match self.node() {
            Node::Null => true,
            Node::Map(map) => map.is_empty(),
            Node::List(items) => items.is_empty(),
            _ => false,
        }
    }

    /// As chaves do topo de um documento mapa (`br.commons` é uma chave); vazio para lista ou documento ausente.
    fn keys(&self) -> Vec<String> {
        self.node()
            .as_map()
            .map(|map| map.keys().map(str::to_owned).collect())
            .unwrap_or_default()
    }

    /// A pasta do arquivo de origem; `None` se não veio de arquivo.
    fn folder(&self) -> Option<PathBuf> {
        self.source().and_then(Path::parent).map(Path::to_path_buf)
    }

    /// O texto em `key`; `None` se ausente.
    fn as_string(&self, key: &str) -> Option<String> {
        read(self, key, |node| node.scalar_text().ok_or_else(String::new))
    }
    /// O inteiro de 8 bits em `key`.
    fn as_byte(&self, key: &str) -> Option<i8> {
        read(self, key, scalars::to_i8)
    }
    /// O inteiro de 16 bits em `key`.
    fn as_short(&self, key: &str) -> Option<i16> {
        read(self, key, scalars::to_i16)
    }
    /// O inteiro de 32 bits em `key`.
    fn as_int(&self, key: &str) -> Option<i32> {
        read(self, key, scalars::to_i32)
    }
    /// O inteiro de 64 bits em `key`.
    fn as_long(&self, key: &str) -> Option<i64> {
        read(self, key, scalars::to_i64)
    }
    /// O decimal de 32 bits em `key`.
    fn as_float(&self, key: &str) -> Option<f32> {
        read(self, key, scalars::to_f32)
    }
    /// O decimal de 64 bits em `key`.
    fn as_double(&self, key: &str) -> Option<f64> {
        read(self, key, scalars::to_f64)
    }
    /// O booleano em `key`.
    fn as_boolean(&self, key: &str) -> Option<bool> {
        read(self, key, scalars::to_bool)
    }

    /// O texto em `key`, ou `default`.
    fn as_string_or(&self, key: &str, default: &str) -> String {
        self.as_string(key).unwrap_or_else(|| default.to_owned())
    }
    /// O inteiro de 8 bits em `key`, ou `default`.
    fn as_byte_or(&self, key: &str, default: i8) -> i8 {
        self.as_byte(key).unwrap_or(default)
    }
    /// O inteiro de 16 bits em `key`, ou `default`.
    fn as_short_or(&self, key: &str, default: i16) -> i16 {
        self.as_short(key).unwrap_or(default)
    }
    /// O inteiro de 32 bits em `key`, ou `default`.
    fn as_int_or(&self, key: &str, default: i32) -> i32 {
        self.as_int(key).unwrap_or(default)
    }
    /// O inteiro de 64 bits em `key`, ou `default`.
    fn as_long_or(&self, key: &str, default: i64) -> i64 {
        self.as_long(key).unwrap_or(default)
    }
    /// O decimal de 32 bits em `key`, ou `default`.
    fn as_float_or(&self, key: &str, default: f32) -> f32 {
        self.as_float(key).unwrap_or(default)
    }
    /// O decimal de 64 bits em `key`, ou `default`.
    fn as_double_or(&self, key: &str, default: f64) -> f64 {
        self.as_double(key).unwrap_or(default)
    }
    /// O booleano em `key`, ou `default`.
    fn as_boolean_or(&self, key: &str, default: bool) -> bool {
        self.as_boolean(key).unwrap_or(default)
    }

    /// Lista de escalares escrita como texto (`"1, 2, 3"`); chave ausente é erro.
    fn as_bytes(&self, key: &str) -> std::result::Result<Vec<i8>, ListError> {
        strings::list(self.as_string(key).as_deref())
    }
    /// Lista de escalares escrita como texto; chave ausente é erro.
    fn as_shorts(&self, key: &str) -> std::result::Result<Vec<i16>, ListError> {
        strings::list(self.as_string(key).as_deref())
    }
    /// Lista de escalares escrita como texto; chave ausente é erro.
    fn as_ints(&self, key: &str) -> std::result::Result<Vec<i32>, ListError> {
        strings::list(self.as_string(key).as_deref())
    }
    /// Lista de escalares escrita como texto; chave ausente é erro.
    fn as_longs(&self, key: &str) -> std::result::Result<Vec<i64>, ListError> {
        strings::list(self.as_string(key).as_deref())
    }
    /// Lista de escalares escrita como texto; chave ausente é erro.
    fn as_floats(&self, key: &str) -> std::result::Result<Vec<f32>, ListError> {
        strings::list(self.as_string(key).as_deref())
    }
    /// Lista de escalares escrita como texto; chave ausente é erro.
    fn as_doubles(&self, key: &str) -> std::result::Result<Vec<f64>, ListError> {
        strings::list(self.as_string(key).as_deref())
    }

    /// Os pares `name`/`value` da lista em `key`; nome repetido fica com o primeiro.
    fn as_tuples(&self, key: &str) -> Vec<Tuple> {
        let mut properties: HashMap<String, String> = HashMap::new();
        let mut order = Vec::new();
        if self.contains(key) {
            for property in self.list(key) {
                let (Some(name), Some(value)) =
                    (property.as_string("name"), property.as_string("value"))
                else {
                    continue;
                };
                if properties.contains_key(&name) {
                    crate::warn!("Duplicate property `{name}` in `{key}`");
                    continue;
                }
                order.push(name.clone());
                properties.insert(name, value);
            }
        }
        order
            .into_iter()
            .filter_map(|name| {
                properties
                    .remove(&name)
                    .map(|value| Tuple::new(name, value))
            })
            .collect()
    }
}

/// O escalar em `key`, convertido por `convert`; a falha de conversão é registrada e vira `None`.
fn read<S, T>(
    serializer: &S,
    key: &str,
    convert: fn(&Node) -> std::result::Result<T, String>,
) -> Option<T>
where
    S: Serializer + ?Sized,
{
    let raw = serializer.raw(key)?;
    if matches!(*raw, Node::Null | Node::List(_) | Node::Map(_)) {
        return None;
    }
    let config = serializer.policy() == Policy::Config;
    let node = match (&*raw, config) {
        (Node::Text(text), true) => Cow::Owned(Node::Text(text.trim().to_owned())),
        _ => raw,
    };
    match convert(&node) {
        Ok(value) => Some(value),
        Err(shown) if config => {
            crate::fatal!("Expected a number, got {shown}");
            None
        }
        Err(shown) => {
            crate::error!("Expected a number, got {shown}");
            None
        }
    }
}

/// O que não cabe em um método de objeto: genéricos sobre o tipo de destino.
pub trait SerializerExt: Serializer {
    /// Materializa o documento inteiro no tipo pedido: tipicamente um `struct` com [`json_record!`].
    fn as_type<T: FromJson>(&self) -> Result<T> {
        T::from_json(self.node())
    }

    /// Materializa um documento que é lista de topo; lista vazia (e aviso) quando não é.
    fn as_list_of<T: FromJson>(&self) -> Result<Vec<T>> {
        match self.node() {
            Node::List(items) => items.iter().map(T::from_json).collect(),
            _ => {
                crate::warn!("Document is not a list");
                Ok(Vec::new())
            }
        }
    }

    /// A constante cujo nome é o texto de `key`, segundo `parse`; `None` se ausente ou se `parse` não a conhece.
    fn as_enum<T>(&self, key: &str, parse: impl Fn(&str) -> Option<T>) -> Option<T> {
        self.as_string(key).and_then(|name| parse(&name))
    }
}

impl<S: Serializer + ?Sized> SerializerExt for S {}

/// Documento novo e vazio, para montar.
pub fn builder() -> DocumentBuilder {
    DocumentBuilder::create()
}

/// Edição de `base`: cópia mutável, mesma origem e política; `base` não muda.
pub fn edit(base: &dyn Serializer) -> DocumentBuilder {
    DocumentBuilder::edit(base)
}

/// Escalares de `overrides` (variáveis de ambiente, mapa de teste) por cima de `base`.
pub fn overlay(
    base: Arc<dyn Serializer>,
    overrides: impl Fn(&str) -> Option<String> + Send + Sync + 'static,
) -> Arc<dyn Serializer> {
    Arc::new(Overlay::new(base, overrides))
}
