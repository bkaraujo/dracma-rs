//! Cria ou edita um documento sem conhecer formato (`DocumentBuilder`).

use super::bind::ToJson;
use super::document::Document;
use super::node::{Map, Node};
use super::trees;
use super::{Policy, Serializer};
use std::path::PathBuf;
use std::sync::Arc;

/// Um par chave/valor para [`DocumentBuilder::append`]: vira uma entrada de mapa.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// A chave.
    pub key: String,
    /// O valor.
    pub value: Node,
}

impl Entry {
    /// O par `key`/`value`.
    pub fn new(key: impl Into<String>, value: impl ToJson) -> Self {
        Self {
            key: key.into(),
            value: value.to_json(),
        }
    }

    /// O mapa de uma entrada só.
    pub fn to_map(&self) -> Map {
        std::iter::once((self.key.clone(), self.value.clone())).collect()
    }
}

/// Trabalha numa cópia mutável da árvore e entrega um [`Document`] imutável novo a cada [`build`](Self::build); a
/// persistência é de cada formato (`yaml::save`). As chaves são caminhos pontuados (`server.port`); os mapas
/// intermediários que faltam são criados.
pub struct DocumentBuilder {
    raw: Map,
    source: Option<PathBuf>,
    policy: Policy,
}

impl DocumentBuilder {
    /// Documento novo, sem origem, com a política de configuração.
    pub fn create() -> Self {
        Self {
            raw: Map::new(),
            source: None,
            policy: Policy::Config,
        }
    }

    /// Edição de um documento existente: mesma origem e política; o original não muda.
    pub fn edit(base: &dyn Serializer) -> Self {
        Self {
            raw: base.node().as_map().cloned().unwrap_or_default(),
            source: base.source().map(PathBuf::from),
            policy: base.policy(),
        }
    }

    /// O documento, sempre novo: o construtor pode continuar.
    pub fn build(&self) -> Arc<Document> {
        Arc::new(Document::new(
            Node::Map(self.raw.clone()),
            self.source.clone(),
            self.policy,
        ))
    }

    /// Esvazia.
    pub fn clear(&mut self) -> &mut Self {
        self.raw.clear();
        self
    }

    /// A chave de topo `key` com o texto `value`.
    pub fn append(&mut self, key: &str, value: &str) -> &mut Self {
        self.append_entries(&[Entry::new(key, value)])
    }

    /// As chaves de topo de cada entrada.
    pub fn append_entries(&mut self, values: &[Entry]) -> &mut Self {
        for entry in values {
            self.raw.insert(entry.key.clone(), entry.value.clone());
        }
        self
    }

    /// Um item `{name: value}` na lista em `key`.
    pub fn append_item(&mut self, key: &str, name: &str, value: impl ToJson) -> &mut Self {
        self.append_items(key, &[Entry::new(name, value)])
    }

    /// Cada entrada como um item (mapa de uma chave) da lista em `key`, que é criada se faltar.
    pub fn append_items(&mut self, key: &str, values: &[Entry]) -> &mut Self {
        let items: Vec<Node> = values
            .iter()
            .map(|entry| Node::Map(entry.to_map()))
            .collect();
        if let Some(steps) = trees::resolve_map(&self.raw, key)
            && let Some(Node::List(existing)) = trees::walk_mut(&mut self.raw, &steps)
        {
            existing.extend(items);
            return self;
        }
        match key.rsplit_once('.') {
            Some((parent, last)) if !parent.is_empty() => {
                if let Node::Map(map) = new_map(&mut self.raw, parent) {
                    map.insert(last, Node::List(items));
                }
            }
            _ => {
                self.raw.insert(key, Node::List(items));
            }
        }
        self
    }

    /// Grava `value` em `key` (caminho pontuado), criando os mapas que faltam; valor mapa ou lista é copiado.
    pub fn put(&mut self, key: &str, value: impl ToJson) -> &mut Self {
        let value = value.to_json();
        let Some((path, item)) = key.rsplit_once('.') else {
            self.raw.insert(key, value);
            return self;
        };
        if let Some(steps) = trees::resolve_map(&self.raw, path)
            && let Some(Node::Map(map)) = trees::walk_mut(&mut self.raw, &steps)
        {
            map.insert(item, value);
        } else if let Node::Map(map) = new_map(&mut self.raw, path) {
            map.insert(item, value);
        }
        self
    }
}

/// O mapa no caminho, criando os que faltam; um segmento que cai numa lista anexa a ela um mapa novo.
fn new_map<'a>(root: &'a mut Map, path: &str) -> &'a mut Node {
    let mut tokens = path.split('.');
    let mut container = descend_map(root, tokens.next().unwrap_or_default());
    for token in tokens {
        container = descend(container, token);
    }
    finish(container)
}

fn descend_map<'a>(map: &'a mut Map, token: &str) -> &'a mut Node {
    if !matches!(map.get(token), Some(Node::Map(_) | Node::List(_))) {
        map.insert(token, Node::Map(Map::new()));
    }
    map.entry_mut(token, Node::default)
}

fn descend<'a>(container: &'a mut Node, token: &str) -> &'a mut Node {
    match container {
        Node::Map(map) => descend_map(map, token),
        Node::List(items) => push_map(items),
        other => other,
    }
}

fn finish(container: &mut Node) -> &mut Node {
    match container {
        Node::Map(_) => container,
        Node::List(items) => push_map(items),
        other => {
            *other = Node::Map(Map::new());
            other
        }
    }
}

fn push_map(items: &mut Vec<Node>) -> &mut Node {
    items.push(Node::Map(Map::new()));
    let last = items.len() - 1;
    &mut items[last]
}
