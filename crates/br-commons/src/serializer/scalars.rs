//! Coerção do escalar cru da árvore para o tipo pedido (`Scalars`): decide o que é número, booleano ou texto; a política
//! de falha (log, valor padrão) é de quem chama.

use super::node::Node;

/// O escalar como texto; `None` para `Null`, lista e mapa.
pub fn to_text(node: &Node) -> Option<String> {
    node.scalar_text()
}

macro_rules! integer {
    ($name:ident, $type:ty) => {
        /// O escalar como inteiro; texto que não é número é erro.
        pub fn $name(node: &Node) -> Result<$type, String> {
            match node {
                Node::Int(value) => Ok(*value as $type),
                Node::Float(value) => Ok(*value as $type),
                Node::Text(text) => text.trim().parse::<$type>().map_err(|_| text.clone()),
                other => Err(other.scalar_text().unwrap_or_default()),
            }
        }
    };
}

integer!(to_i8, i8);
integer!(to_i16, i16);
integer!(to_i32, i32);
integer!(to_i64, i64);

/// O escalar como decimal; texto que não é número é erro.
pub fn to_f64(node: &Node) -> Result<f64, String> {
    match node {
        Node::Int(value) => Ok(*value as f64),
        Node::Float(value) => Ok(*value),
        Node::Big(digits) => digits.parse().map_err(|_| digits.clone()),
        Node::Text(text) => text.trim().parse().map_err(|_| text.clone()),
        other => Err(other.scalar_text().unwrap_or_default()),
    }
}

/// O escalar como decimal de 32 bits.
pub fn to_f32(node: &Node) -> Result<f32, String> {
    to_f64(node).map(|value| value as f32)
}

/// O escalar como booleano: `Bool`, ou o texto `true` em qualquer caixa (o resto é `false`, como `Boolean.parseBoolean`).
pub fn to_bool(node: &Node) -> Result<bool, String> {
    match node {
        Node::Bool(value) => Ok(*value),
        other => Ok(other
            .scalar_text()
            .is_some_and(|text| text.eq_ignore_ascii_case("true"))),
    }
}
