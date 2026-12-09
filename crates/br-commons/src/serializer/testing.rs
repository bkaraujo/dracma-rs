//! Auxiliares dos testes do serializador.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// Pasta temporária única, removida ao sair de escopo.
pub(crate) struct TempDir(PathBuf);

impl TempDir {
    pub(crate) fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "br-commons-serializer-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        std::fs::create_dir_all(&dir).expect("temp dir");
        Self(dir)
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }

    pub(crate) fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

use super::document::Document;
use super::node::{Map, Node};
use super::{Policy, Serializer};
use std::sync::Arc;

/// Um mapa de nós, na ordem escrita.
pub(crate) fn map(pairs: Vec<(&str, Node)>) -> Node {
    Node::Map(pairs.into_iter().collect::<Map>())
}

/// Um texto como nó.
pub(crate) fn text(value: &str) -> Node {
    Node::Text(value.to_owned())
}

/// Um documento de configuração em memória (o que `Yaml.from(Map)` era).
pub(crate) fn config(pairs: Vec<(&str, Node)>) -> Arc<dyn Serializer> {
    Arc::new(Document::new(map(pairs), None, Policy::Config))
}
