//! O que todo formato compartilha (`parser.Format`), sobre seu [`emitter`](Format::emitter) (sintaxe para eventos) e seu
//! [`printer`](Format::printer) (eventos para texto): ler texto ou arquivo para um [`Document`] pelo cache, escrever um valor
//! como texto e salvar um documento em arquivo, o que o tira do cache. Arquivo ausente é documento vazio; arquivo que falha
//! ao ler registra o erro e também é vazio. Texto inválido falha com [`SerializerError`], vinda do emissor.

use super::bind::ToJson;
use super::cache::{self, Source};
use super::document::Document;
use super::error::Result;
use super::events::{Emitter, Pipeline, Printer, Repeated};
use super::node::{Map, Node};
use super::{Policy, Serializer};
use std::path::Path;
use std::sync::Arc;

/// Um formato: política, regra de chave repetida, emissor e impressor; o resto vem pronto.
pub trait Format {
    /// O nome do formato: separa, no cache, o mesmo texto lido por formatos diferentes.
    fn name(&self) -> &'static str;

    /// Como os documentos tratam escalares.
    fn policy(&self) -> Policy;

    /// O que uma chave repetida no mesmo mapa faz.
    fn repeated(&self) -> Repeated;

    /// Os eventos de `text`, para qualquer [`Processor`](super::Processor).
    fn emitter(&self, text: &str) -> Box<dyn Emitter>;

    /// Impressor de texto do formato, para eventos de qualquer emissor.
    fn printer(&self) -> Box<dyn Printer>;

    /// O que um arquivo recebe além do documento impresso: uma declaração antes, uma quebra de linha depois.
    fn file(&self, text: String, _path: &Path) -> String {
        text
    }

    /// A árvore antes de virar documento; o formato recusa aqui o que não sabe representar.
    fn checked(&self, tree: Option<Node>, _source: Option<&Path>) -> Result<Option<Node>> {
        Ok(tree)
    }

    /// A árvore de `text`: mapa, lista ou escalar; `None` quando vazio.
    fn tree(&self, text: &str) -> Result<Option<Node>> {
        let tree = Pipeline::tree_with(&*self.emitter(text), self.repeated())?;
        self.checked(tree, None)
    }

    /// Lê e valida o texto; texto igual dentro da janela do cache devolve o mesmo documento.
    fn read_text(&self, text: &str) -> Result<Arc<Document>> {
        cache::cached(Source::Text(format!("{}\0{text}", self.name())), || {
            let tree = self.tree(text)?.unwrap_or_default();
            Ok(Arc::new(Document::new(tree, None, self.policy())))
        })
    }

    /// Documento vazio quando o arquivo falta ou não lê; arquivo igual dentro da janela não é lido de novo.
    fn read_path(&self, path: Option<&Path>) -> Arc<Document> {
        let Some(path) = path else {
            return Arc::new(Document::empty(None, self.policy()));
        };
        let loaded: Result<Arc<Document>> =
            cache::cached(Source::path(path), || Ok(Arc::new(self.load(path))));
        loaded
            .unwrap_or_else(|_| Arc::new(Document::empty(Some(path.to_path_buf()), self.policy())))
    }

    /// Um documento sobre a cópia de `tree`, sem origem e fora do cache.
    fn read_map(&self, tree: Map) -> Arc<Document> {
        Arc::new(Document::new(Node::Map(tree), None, self.policy()))
    }

    /// Escreve qualquer valor como texto do formato.
    fn write_node(&self, node: &Node) -> Result<String> {
        Pipeline::print(&super::NodeEmitter(node), self.printer())
    }

    /// Escreve qualquer [`ToJson`] como texto do formato.
    fn write(&self, value: &dyn ToJson) -> Result<String> {
        self.write_node(&value.to_json())
    }

    /// Grava no arquivo de onde o documento veio; aviso se não veio de arquivo.
    fn save(&self, document: &dyn Serializer) {
        match document.source() {
            Some(path) => self.save_to(document, path),
            None => crate::warn!("Failed to save: document not loaded from a known file"),
        }
    }

    /// Grava `document` em `path` e o tira do cache, mesmo se a escrita falhar.
    fn save_to(&self, document: &dyn Serializer, path: &Path) {
        self.save_file(document, path);
    }

    #[doc(hidden)]
    fn save_file(&self, document: &dyn Serializer, path: &Path) {
        crate::debug!("Writing {}", path.display());
        let written = self
            .write_node(document.node())
            .map_err(|error| error.to_string())
            .and_then(|text| {
                std::fs::write(path, self.file(text, path)).map_err(|error| error.to_string())
            });
        if let Err(error) = written {
            crate::error!("Failed to write {}: {error}", path.display());
        }
        cache::invalidate(&Source::path(path));
    }

    #[doc(hidden)]
    fn load(&self, path: &Path) -> Document {
        let empty = || Document::empty(Some(path.to_path_buf()), self.policy());
        match std::fs::metadata(path) {
            Err(_) => return empty(),
            Ok(meta) if meta.len() == 0 => return empty(),
            Ok(_) => {}
        }
        let read = std::fs::read_to_string(path)
            .map_err(|error| error.to_string())
            .and_then(|text| {
                Pipeline::tree_with(&*self.emitter(&text), self.repeated())
                    .and_then(|tree| self.checked(tree, Some(path)))
                    .map_err(|error| error.to_string())
            });
        match read {
            Ok(tree) => Document::new(
                tree.unwrap_or_default(),
                Some(path.to_path_buf()),
                self.policy(),
            ),
            Err(error) => {
                crate::error!("Failed to read {}: {error}", path.display());
                empty()
            }
        }
    }
}
