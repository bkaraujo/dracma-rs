//! A árvore comum: a única representação interna de todo documento, qualquer que seja o formato.

use std::collections::HashMap;

/// Um valor da árvore: escalar (`Null`, `Bool`, `Int`, `Big`, `Float`, `Text`), lista ou mapa ordenado.
///
/// `Int` é o inteiro que cabe em `i64`; `Big` guarda os dígitos (com sinal) do que não cabe, já que a `std` não tem
/// inteiro grande. Texto numérico nunca vira número aqui: quem lê decide (YAML sim, JSON sim, XML não).
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Node {
    /// Ausência de valor.
    #[default]
    Null,
    /// Booleano.
    Bool(bool),
    /// Inteiro de 64 bits.
    Int(i64),
    /// Inteiro além de 64 bits, em dígitos decimais com sinal opcional `-`.
    Big(String),
    /// Decimal.
    Float(f64),
    /// Texto.
    Text(String),
    /// Lista.
    List(Vec<Node>),
    /// Mapa que mantém a ordem de inserção.
    Map(Map),
}

impl Node {
    /// Se é escalar (nem lista nem mapa).
    pub fn is_scalar(&self) -> bool {
        !matches!(self, Node::List(_) | Node::Map(_))
    }

    /// O texto do escalar, como o Java `toString`; `None` para lista e mapa.
    pub fn scalar_text(&self) -> Option<String> {
        match self {
            Node::Null | Node::List(_) | Node::Map(_) => None,
            Node::Bool(value) => Some(value.to_string()),
            Node::Int(value) => Some(value.to_string()),
            Node::Big(digits) => Some(digits.clone()),
            Node::Float(value) => Some(float_text(*value)),
            Node::Text(text) => Some(text.clone()),
        }
    }

    /// O valor de `key` quando é um mapa.
    pub fn get(&self, key: &str) -> Option<&Node> {
        match self {
            Node::Map(map) => map.get(key),
            _ => None,
        }
    }

    /// O mapa, se for um.
    pub fn as_map(&self) -> Option<&Map> {
        match self {
            Node::Map(map) => Some(map),
            _ => None,
        }
    }

    /// A lista, se for uma.
    pub fn as_list(&self) -> Option<&[Node]> {
        match self {
            Node::List(items) => Some(items),
            _ => None,
        }
    }

    /// O inteiro da forma que couber: `Int` em `i64`, senão `Big`.
    pub fn integer(digits: &str) -> Node {
        digits
            .parse::<i64>()
            .map_or_else(|_| Node::Big(digits.to_owned()), Node::Int)
    }

    /// Nome do tipo, para mensagens.
    pub fn type_name(&self) -> &'static str {
        match self {
            Node::Null => "Null",
            Node::Bool(_) => "Boolean",
            Node::Int(_) => "Integer",
            Node::Big(_) => "BigInteger",
            Node::Float(_) => "Double",
            Node::Text(_) => "String",
            Node::List(_) => "List",
            Node::Map(_) => "Map",
        }
    }
}

/// O decimal como o Java `Double.toString` o mostra (`1.0`, `0.5`, `NaN`, `Infinity`).
pub fn float_text(value: f64) -> String {
    if value.is_nan() {
        "NaN".to_owned()
    } else if value.is_infinite() {
        if value > 0.0 { "Infinity" } else { "-Infinity" }.to_owned()
    } else {
        format!("{value:?}")
    }
}

/// Mapa de texto para [`Node`] que mantém a ordem de inserção; repetir a chave troca o valor e conserva o lugar.
#[derive(Debug, Clone, Default)]
pub struct Map {
    entries: Vec<(String, Node)>,
    index: HashMap<String, usize>,
}

impl Map {
    /// Mapa vazio.
    pub fn new() -> Self {
        Self::default()
    }

    /// Quantas entradas.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Se não tem entradas.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// O valor de `key`.
    pub fn get(&self, key: &str) -> Option<&Node> {
        self.index.get(key).map(|&at| &self.entries[at].1)
    }

    /// O valor de `key`, para alterar.
    pub fn get_mut(&mut self, key: &str) -> Option<&mut Node> {
        let at = *self.index.get(key)?;
        Some(&mut self.entries[at].1)
    }

    /// Se tem a chave (mesmo com valor `Null`).
    pub fn contains_key(&self, key: &str) -> bool {
        self.index.contains_key(key)
    }

    /// Grava `value` em `key`; devolve o valor anterior.
    pub fn insert(&mut self, key: impl Into<String>, value: Node) -> Option<Node> {
        let key = key.into();
        match self.index.get(&key) {
            Some(&at) => Some(std::mem::replace(&mut self.entries[at].1, value)),
            None => {
                self.index.insert(key.clone(), self.entries.len());
                self.entries.push((key, value));
                None
            }
        }
    }

    /// O valor de `key`, criado por `make` se faltar.
    pub fn entry_mut(&mut self, key: &str, make: impl FnOnce() -> Node) -> &mut Node {
        let at = match self.index.get(key) {
            Some(&at) => at,
            None => {
                self.index.insert(key.to_owned(), self.entries.len());
                self.entries.push((key.to_owned(), make()));
                self.entries.len() - 1
            }
        };
        &mut self.entries[at].1
    }

    /// Remove tudo.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.index.clear();
    }

    /// As entradas, na ordem.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Node)> {
        self.entries
            .iter()
            .map(|(key, value)| (key.as_str(), value))
    }

    /// As chaves, na ordem.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|(key, _)| key.as_str())
    }
}

impl PartialEq for Map {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len()
            && self
                .iter()
                .all(|(key, value)| other.get(key) == Some(value))
    }
}

impl<K: Into<String>> FromIterator<(K, Node)> for Map {
    fn from_iter<I: IntoIterator<Item = (K, Node)>>(iter: I) -> Self {
        let mut map = Map::new();
        for (key, value) in iter {
            map.insert(key, value);
        }
        map
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_keeps_order_and_replaces_in_place() {
        let mut map = Map::new();
        map.insert("b", Node::Int(1));
        map.insert("a", Node::Int(2));
        map.insert("b", Node::Int(3));
        assert_eq!(map.keys().collect::<Vec<_>>(), ["b", "a"]);
        assert_eq!(map.get("b"), Some(&Node::Int(3)));
    }

    #[test]
    fn integers_fall_back_to_big() {
        assert_eq!(Node::integer("42"), Node::Int(42));
        assert_eq!(
            Node::integer("123456789012345678901234567890"),
            Node::Big("123456789012345678901234567890".into())
        );
    }

    #[test]
    fn floats_read_like_java() {
        assert_eq!(float_text(1.0), "1.0");
        assert_eq!(float_text(0.5), "0.5");
        assert_eq!(float_text(f64::NAN), "NaN");
    }
}
