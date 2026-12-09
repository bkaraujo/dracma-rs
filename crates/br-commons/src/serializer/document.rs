//! A representação interna de todo documento lido, seja qual for o formato: uma árvore [`Node`] imutável.

use super::bind::ToJson;
use super::node::{Map, Node};
use super::trees;
use super::{Policy, Serializer};
use std::borrow::Cow;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// Documento imutável: a árvore, o arquivo de origem (se houve) e a [`Policy`]. Os formatos só leem e validam; chegam
/// aqui por [`Document::new`]; [`DocumentBuilder`](super::DocumentBuilder) cria e edita; a leitura é por [`Serializer`].
///
/// Valor escalar é uma consulta na árvore mais uma coerção, sem cache. [`subtree`](Serializer::subtree) e
/// [`list`](Serializer::list) constroem objetos, então ficam guardados por caminho para sempre: a árvore nunca muda, não há o
/// que invalidar. A imutabilidade é o que permite dividir a mesma instância entre threads.
#[derive(Debug)]
pub struct Document {
    tree: Node,
    source: Option<PathBuf>,
    policy: Policy,
    subtrees: Mutex<HashMap<String, Option<Arc<Document>>>>,
    lists: Mutex<HashMap<String, Vec<Arc<dyn Serializer>>>>,
}

impl std::fmt::Debug for dyn Serializer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self}")
    }
}

impl std::fmt::Display for dyn Serializer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.source() {
            Some(path) => write!(f, "{}", path.display()),
            None => write!(f, "{:?}", self.node()),
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Document {
    /// O documento de `tree` (que passa a ser dele), de `source` (se veio de arquivo), com `policy`.
    pub fn new(tree: Node, source: Option<PathBuf>, policy: Policy) -> Self {
        Self {
            tree,
            source,
            policy,
            subtrees: Mutex::new(HashMap::new()),
            lists: Mutex::new(HashMap::new()),
        }
    }

    /// Documento sem conteúdo (mapa vazio).
    pub fn empty(source: Option<PathBuf>, policy: Policy) -> Self {
        Self::new(Node::Map(Map::new()), source, policy)
    }

    fn build_subtree(&self, key: &str) -> Option<Arc<Document>> {
        if !matches!(self.tree, Node::Map(_)) {
            return None;
        }
        let found = trees::find(&self.tree, key)?;
        let tree = match found {
            Node::Map(_) => found.clone(),
            Node::List(_) => {
                let name = key.rsplit_once('.').map_or(key, |(_, last)| last);
                Node::Map(std::iter::once((name, found.clone())).collect())
            }
            _ => return None,
        };
        Some(Arc::new(Document::new(
            tree,
            self.source.clone(),
            self.policy,
        )))
    }

    fn build_list(&self, key: &str) -> Vec<Arc<dyn Serializer>> {
        let found = match &self.tree {
            Node::Map(_) => trees::find(&self.tree, key),
            _ => None,
        };
        let Some(Node::List(entries)) = found else {
            crate::warn!("Key must relate to a list: {key}");
            return Vec::new();
        };
        entries
            .iter()
            .map(|entry| {
                Arc::new(Document::new(
                    entry.clone(),
                    self.source.clone(),
                    self.policy,
                )) as Arc<dyn Serializer>
            })
            .collect()
    }
}

impl Serializer for Document {
    fn node(&self) -> &Node {
        &self.tree
    }

    fn source(&self) -> Option<&Path> {
        self.source.as_deref()
    }

    fn policy(&self) -> Policy {
        self.policy
    }

    fn raw(&self, key: &str) -> Option<Cow<'_, Node>> {
        trees::find(&self.tree, key).map(Cow::Borrowed)
    }

    fn contains(&self, key: &str) -> bool {
        matches!(self.tree, Node::Map(_)) && trees::find(&self.tree, key).is_some()
    }

    fn subtree(&self, key: &str) -> Option<Arc<dyn Serializer>> {
        let mut built = lock(&self.subtrees);
        let sub = built
            .entry(key.to_owned())
            .or_insert_with(|| self.build_subtree(key));
        sub.clone().map(|document| document as Arc<dyn Serializer>)
    }

    fn list(&self, key: &str) -> Vec<Arc<dyn Serializer>> {
        let mut built = lock(&self.lists);
        built
            .entry(key.to_owned())
            .or_insert_with(|| self.build_list(key))
            .clone()
    }
}

impl ToJson for Document {
    fn to_json(&self) -> Node {
        self.tree.clone()
    }
}
