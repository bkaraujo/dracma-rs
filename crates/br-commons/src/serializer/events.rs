//! Eventos de documento, no estilo SAX, comuns a todo formato.
//!
//! Um [`Emitter`] lê uma fonte (texto de JSON, YAML ou XML, um valor) e manda a estrutura, em ordem, a um
//! [`Processor`], que monta o que precisa: a árvore ([`TreeProcessor`]) ou texto de um formato (os [`Printer`]s). Qualquer
//! emissor alimenta qualquer processador: ler é emissor do formato para árvore; escrever é [`NodeEmitter`] para impressor;
//! converter é o emissor de um formato para o impressor de outro, sem árvore no meio.

use super::error::{Result, SerializerError};
use super::node::{Map, Node};

/// Recebe a estrutura de um documento, em ordem: um valor é um [`scalar`](Processor::scalar), um mapa
/// (`start_map`, `key` e o valor de cada entrada, `end_map`) ou uma lista (`start_list`, os valores, `end_list`). Um
/// documento é um valor, ou nenhum quando vazio.
pub trait Processor {
    /// Abre um mapa.
    fn start_map(&mut self);
    /// A chave do próximo valor do mapa aberto; sempre texto.
    fn key(&mut self, name: &str);
    /// Fecha o mapa.
    fn end_map(&mut self);
    /// Abre uma lista.
    fn start_list(&mut self);
    /// Fecha a lista.
    fn end_list(&mut self);
    /// Um escalar: `Null`, `Bool`, `Int`, `Big`, `Float` ou `Text` (nunca lista nem mapa).
    fn scalar(&mut self, value: &Node);
}

/// Um [`Processor`] que escreve o documento como texto de um formato; [`text`](Printer::text) depois do documento.
pub trait Printer: Processor {
    /// O texto escrito até aqui.
    fn text(&self) -> String;
    /// Quando o impressor recusou um evento (nome inválido, caractere proibido), o erro; vale depois do documento.
    fn failure(&self) -> Option<SerializerError> {
        None
    }
}

/// Fonte de um documento que manda a estrutura a um [`Processor`]. Fonte inválida falha com [`SerializerError`] que diz
/// onde.
pub trait Emitter {
    /// Envia o documento inteiro.
    fn emit(&self, processor: &mut dyn Processor) -> Result<()>;
}

impl<F: Fn(&mut dyn Processor) -> Result<()>> Emitter for F {
    fn emit(&self, processor: &mut dyn Processor) -> Result<()> {
        self(processor)
    }
}

impl<P: Processor + ?Sized> Processor for Box<P> {
    fn start_map(&mut self) {
        (**self).start_map();
    }
    fn key(&mut self, name: &str) {
        (**self).key(name);
    }
    fn end_map(&mut self) {
        (**self).end_map();
    }
    fn start_list(&mut self) {
        (**self).start_list();
    }
    fn end_list(&mut self) {
        (**self).end_list();
    }
    fn scalar(&mut self, value: &Node) {
        (**self).scalar(value);
    }
}

impl<P: Printer + ?Sized> Printer for Box<P> {
    fn text(&self) -> String {
        (**self).text()
    }
    fn failure(&self) -> Option<SerializerError> {
        (**self).failure()
    }
}

/// Executa um [`Emitter`] em um [`Processor`].
pub struct Pipeline;

impl Pipeline {
    /// `processor`, depois de receber o documento inteiro de `emitter`.
    pub fn run<P: Processor>(emitter: &dyn Emitter, mut processor: P) -> Result<P> {
        emitter.emit(&mut processor)?;
        Ok(processor)
    }

    /// Como [`run`](Pipeline::run) para um [`Printer`]: o texto, ou o erro que o impressor registrou.
    pub fn print<P: Printer>(emitter: &dyn Emitter, printer: P) -> Result<String> {
        let printer = Self::run(emitter, printer)?;
        match printer.failure() {
            Some(error) => Err(error),
            None => Ok(printer.text()),
        }
    }

    /// A representação interna do documento de `emitter`; chave repetida substitui a anterior.
    pub fn tree(emitter: &dyn Emitter) -> Result<Option<Node>> {
        Self::tree_with(emitter, Repeated::Replace)
    }

    /// Como [`tree`](Pipeline::tree), com a regra de `repeated` para chave repetida.
    pub fn tree_with(emitter: &dyn Emitter, repeated: Repeated) -> Result<Option<Node>> {
        Self::run(emitter, TreeProcessor::new(repeated))?.result()
    }
}

/// O que uma chave repetida no mesmo mapa faz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Repeated {
    /// O valor posterior substitui o anterior (JSON).
    Replace,
    /// Os valores se juntam em uma lista, em ordem (XML: elementos irmãos repetidos).
    Collect,
}

enum Open {
    Map {
        map: Map,
        key: Option<String>,
        /// Chaves cujo valor virou lista por repetição, ainda abertas a mais valores.
        collected: Vec<String>,
    },
    List(Vec<Node>),
}

/// Monta a única representação interna a partir dos eventos. Eventos fora de ordem (chave fora de mapa, valor sem chave,
/// segundo documento) são defeito do emissor: [`SerializerError`] de estado, dado por [`result`](TreeProcessor::result).
pub struct TreeProcessor {
    repeated: Repeated,
    open: Vec<Open>,
    result: Option<Node>,
    done: bool,
    fault: Option<SerializerError>,
}

impl TreeProcessor {
    /// Processador com a regra de chave repetida `repeated`.
    pub fn new(repeated: Repeated) -> Self {
        Self {
            repeated,
            open: Vec::new(),
            result: None,
            done: false,
            fault: None,
        }
    }

    /// O documento; `None` quando era vazio.
    pub fn result(mut self) -> Result<Option<Node>> {
        if let Some(fault) = self.fault.take() {
            return Err(fault);
        }
        if !self.open.is_empty() {
            return Err(SerializerError::out_of_order("result"));
        }
        Ok(self.result)
    }

    fn fail(&mut self, event: &str) {
        if self.fault.is_none() {
            self.fault = Some(SerializerError::out_of_order(event));
        }
    }

    fn value(&mut self, value: Node) {
        let fault = match self.open.last_mut() {
            None if self.done => Some("second document"),
            None => {
                self.result = Some(value);
                self.done = true;
                None
            }
            Some(Open::List(items)) => {
                items.push(value);
                None
            }
            Some(Open::Map {
                map,
                key,
                collected,
            }) => match key.take() {
                None => Some("value without key"),
                Some(name) => {
                    put(map, collected, self.repeated, name, value);
                    None
                }
            },
        };
        if let Some(event) = fault {
            self.fail(event);
        }
    }
}

/// Grava `value` em `name`: substitui ou, em [`Repeated::Collect`], junta em lista.
fn put(map: &mut Map, collected: &mut Vec<String>, repeated: Repeated, name: String, value: Node) {
    if repeated != Repeated::Collect || !map.contains_key(&name) {
        map.insert(name, value);
        return;
    }
    let previous = map.get_mut(&name).map(std::mem::take).unwrap_or_default();
    let list = match previous {
        Node::List(mut items) if collected.contains(&name) => {
            items.push(value);
            items
        }
        previous => {
            collected.push(name.clone());
            vec![previous, value]
        }
    };
    map.insert(name, Node::List(list));
}

impl Processor for TreeProcessor {
    fn start_map(&mut self) {
        self.open.push(Open::Map {
            map: Map::new(),
            key: None,
            collected: Vec::new(),
        });
    }

    fn key(&mut self, name: &str) {
        match self.open.last_mut() {
            Some(Open::Map { key, .. }) if key.is_none() => *key = Some(name.to_owned()),
            _ => self.fail(&format!("key {name}")),
        }
    }

    fn end_map(&mut self) {
        match self.open.pop() {
            Some(Open::Map { map, key: None, .. }) => self.value(Node::Map(map)),
            other => {
                self.open.extend(other);
                self.fail("endMap");
            }
        }
    }

    fn start_list(&mut self) {
        self.open.push(Open::List(Vec::new()));
    }

    fn end_list(&mut self) {
        match self.open.pop() {
            Some(Open::List(items)) => self.value(Node::List(items)),
            other => {
                self.open.extend(other);
                self.fail("endList");
            }
        }
    }

    fn scalar(&mut self, value: &Node) {
        self.value(value.clone());
    }
}

/// Um [`Node`] como documento: a árvore inteira em eventos, na ordem.
pub struct NodeEmitter<'a>(pub &'a Node);

impl Emitter for NodeEmitter<'_> {
    fn emit(&self, processor: &mut dyn Processor) -> Result<()> {
        emit_node(processor, self.0);
        Ok(())
    }
}

fn emit_node(processor: &mut dyn Processor, node: &Node) {
    match node {
        Node::Map(map) => {
            processor.start_map();
            for (key, value) in map.iter() {
                processor.key(key);
                emit_node(processor, value);
            }
            processor.end_map();
        }
        Node::List(items) => {
            processor.start_list();
            for item in items {
                emit_node(processor, item);
            }
            processor.end_list();
        }
        scalar => processor.scalar(scalar),
    }
}
