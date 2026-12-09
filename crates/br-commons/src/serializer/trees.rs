//! Navegação na árvore comum: chaves pontuadas (`server.ports.0.number`), em que cada segmento indexa um mapa pela
//! chave ou uma lista pela posição.

use super::node::{Map, Node};

/// Resolve a chave pontuada a partir de `root`; `None` se algum segmento não existe. Um mapa pode ter chave com ponto
/// (`br.commons`): vale a chave inteira, ou o prefixo mais longo que existir.
pub fn find<'a>(root: &'a Node, key: &str) -> Option<&'a Node> {
    match root {
        Node::Map(map) => {
            if let Some(found) = map.get(key) {
                return Some(found);
            }
            key.match_indices('.').rev().find_map(|(dot, _)| {
                let child = map.get(&key[..dot])?;
                find(child, &key[dot + 1..])
            })
        }
        Node::List(items) => {
            let (head, rest) = key
                .split_once('.')
                .map_or((key, None), |(h, r)| (h, Some(r)));
            let item = element(items, head)?;
            rest.map_or(Some(item), |rest| find(item, rest))
        }
        _ => None,
    }
}

/// Um passo do caminho já resolvido: chave de mapa ou posição de lista.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Chave de mapa (pode conter pontos).
    Key(String),
    /// Posição em lista.
    Index(usize),
}

/// Os passos que levam de `root` ao valor de `key`, pela mesma regra de [`find`]; `None` se não existe.
pub fn resolve(root: &Node, key: &str) -> Option<Vec<Step>> {
    match root {
        Node::Map(map) => resolve_map(map, key),
        Node::List(items) => {
            let (head, rest) = key
                .split_once('.')
                .map_or((key, None), |(h, r)| (h, Some(r)));
            let index = head.parse::<usize>().ok().filter(|&at| at < items.len())?;
            let mut steps = vec![Step::Index(index)];
            if let Some(rest) = rest {
                steps.extend(resolve(items.get(index)?, rest)?);
            }
            Some(steps)
        }
        _ => None,
    }
}

/// Como [`resolve`], a partir de um mapa.
pub fn resolve_map(map: &Map, key: &str) -> Option<Vec<Step>> {
    if map.contains_key(key) {
        return Some(vec![Step::Key(key.to_owned())]);
    }
    key.match_indices('.').rev().find_map(|(dot, _)| {
        let child = map.get(&key[..dot])?;
        let mut steps = vec![Step::Key(key[..dot].to_owned())];
        steps.extend(resolve(child, &key[dot + 1..])?);
        Some(steps)
    })
}

/// O valor no fim de `steps`, a partir do mapa `root`, para alterar.
pub fn walk_mut<'a>(root: &'a mut Map, steps: &[Step]) -> Option<&'a mut Node> {
    let (Step::Key(first), rest) = steps.split_first()? else {
        return None;
    };
    let mut node = root.get_mut(first)?;
    for step in rest {
        node = match (node, step) {
            (Node::Map(map), Step::Key(key)) => map.get_mut(key)?,
            (Node::List(items), Step::Index(at)) => items.get_mut(*at)?,
            _ => return None,
        };
    }
    Some(node)
}

fn element<'a>(items: &'a [Node], token: &str) -> Option<&'a Node> {
    let Ok(index) = token.parse::<usize>() else {
        crate::fatal!("Expected a number, got {token}");
        return None;
    };
    let item = items.get(index);
    if item.is_none() {
        crate::warn!(
            "Element index ({index}) beyond bounds ({})",
            items.len().saturating_sub(1)
        );
    }
    item
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(pairs: Vec<(&str, Node)>) -> Node {
        Node::Map(pairs.into_iter().collect::<Map>())
    }

    #[test]
    fn walks_maps_and_lists() {
        let tree = map(vec![(
            "server",
            map(vec![(
                "ports",
                Node::List(vec![map(vec![("number", Node::Int(80))])]),
            )]),
        )]);
        assert_eq!(find(&tree, "server.ports.0.number"), Some(&Node::Int(80)));
        assert_eq!(find(&tree, "server.ports.1"), None);
        assert_eq!(find(&tree, "server.none"), None);
    }

    #[test]
    fn a_key_may_hold_dots() {
        let tree = map(vec![(
            "logger",
            map(vec![("br.commons", Node::Text("ERROR".into()))]),
        )]);
        assert_eq!(
            find(&tree, "logger.br.commons"),
            Some(&Node::Text("ERROR".into()))
        );
    }
}
