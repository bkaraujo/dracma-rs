//! Cache global dos documentos já lidos, por origem (`DocumentCache`).

use super::document::Document;
use super::lru::LruCache;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, LazyLock};

/// De onde veio o documento: o caminho absoluto normalizado do arquivo, o recurso, ou o próprio texto.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Source {
    /// Arquivo.
    Path(PathBuf),
    /// Recurso nomeado.
    Resource(String),
    /// Texto JSON ou XML.
    Text(String),
}

impl Source {
    /// O arquivo `path`, absoluto e normalizado (sem exigir que exista).
    pub fn path(path: &Path) -> Self {
        let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
        let mut normal = PathBuf::new();
        for component in absolute.components() {
            match component {
                Component::CurDir => {}
                Component::ParentDir => {
                    normal.pop();
                }
                other => normal.push(other),
            }
        }
        Source::Path(normal)
    }
}

static CACHE: LazyLock<LruCache<Source, Arc<Document>>> = LazyLock::new(LruCache::standard);

/// O documento da origem, lido por `reader` só quando não está no cache ou a janela venceu. Um [`Document`] é imutável:
/// a mesma instância serve a todas as threads; quem grava na origem chama [`invalidate`]. Leitura que falha não é guardada.
pub fn cached<E>(
    source: Source,
    reader: impl FnOnce() -> Result<Arc<Document>, E>,
) -> Result<Arc<Document>, E> {
    if let Some(hit) = CACHE.lookup(&source) {
        return Ok(hit);
    }
    let document = reader()?;
    CACHE.put(source, Arc::clone(&document));
    Ok(document)
}

/// Esquece a origem.
pub fn invalidate(source: &Source) {
    CACHE.invalidate(source);
}
