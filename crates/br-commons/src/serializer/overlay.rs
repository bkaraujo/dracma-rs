//! O [`Serializer`] com uma camada de sobreposição por chave (`Overlay`).

use super::node::Node;
use super::{Policy, Serializer};
use std::borrow::Cow;
use std::path::Path;
use std::sync::Arc;

type Overrides = Box<dyn Fn(&str) -> Option<String> + Send + Sync>;

/// Leituras de escalar consultam `overrides` primeiro e só caem em `base` quando a chave não tem valor lá. A fonte é de
/// quem chama (variáveis de ambiente, um mapa de teste) e é consultada a cada leitura: o valor definido depois da criação
/// vale. Estrutura (`list`, `subtree`) e binding vão para `base`, sem sobreposição. O valor presente na sobreposição nunca
/// cai em silêncio no valor do documento: texto que devia ser número é falha catastrófica (`fatal`).
pub struct Overlay {
    base: Arc<dyn Serializer>,
    overrides: Overrides,
}

impl Overlay {
    /// A sobreposição `overrides` sobre `base`.
    pub fn new(
        base: Arc<dyn Serializer>,
        overrides: impl Fn(&str) -> Option<String> + Send + Sync + 'static,
    ) -> Self {
        Self {
            base,
            overrides: Box::new(overrides),
        }
    }

    /// O documento por baixo: persistir uma sobreposição grava `base`, sem os valores sobrepostos.
    pub fn base(&self) -> &Arc<dyn Serializer> {
        &self.base
    }
}

impl Serializer for Overlay {
    fn node(&self) -> &Node {
        self.base.node()
    }

    fn source(&self) -> Option<&Path> {
        self.base.source()
    }

    fn policy(&self) -> Policy {
        // O valor sobreposto chega aparado; a falha de número é sempre catastrófica.
        match self.base.policy() {
            Policy::Wire => Policy::Wire,
            Policy::Config => Policy::Config,
        }
    }

    fn raw(&self, key: &str) -> Option<Cow<'_, Node>> {
        match (self.overrides)(key) {
            Some(text) => Some(Cow::Owned(Node::Text(text.trim().to_owned()))),
            None => self.base.raw(key),
        }
    }

    fn contains(&self, key: &str) -> bool {
        (self.overrides)(key).is_some() || self.base.contains(key)
    }

    fn subtree(&self, key: &str) -> Option<Arc<dyn Serializer>> {
        self.base.subtree(key)
    }

    fn list(&self, key: &str) -> Vec<Arc<dyn Serializer>> {
        self.base.list(key)
    }
}
