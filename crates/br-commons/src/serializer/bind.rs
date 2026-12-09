//! Binding sem reflexão: [`ToJson`] leva um valor à árvore, [`FromJson`] traz a árvore de volta a um tipo.
//!
//! Os escalares, `Option`, `Vec`, `BTreeMap` e [`Node`] já têm as duas; `struct` e `enum` ganham pelas macros
//! [`json_record!`](crate::json_record) e [`json_enum!`](crate::json_enum), que fazem o que a reflexão fazia (record pelos
//! componentes, enum pelo nome).

use super::Serializer;
use super::error::{Result, SerializerError};
use super::node::{Map, Node};
use super::scalars;
use crate::locale::ErrorKey;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Um valor como árvore: o que [`ValueEmitter`](super::NodeEmitter) mandava a um impressor.
pub trait ToJson {
    /// A árvore do valor.
    fn to_json(&self) -> Node;
}

/// Um tipo montado a partir da árvore.
pub trait FromJson: Sized {
    /// O valor de `node`; `Null` onde o tipo não aceita ausência é erro.
    fn from_json(node: &Node) -> Result<Self>;
}

static NULL: Node = Node::Null;

/// O valor de `name` no mapa `node`; `Null` quando falta. Para as macros.
#[doc(hidden)]
pub fn field<'a>(map: &'a Map, name: &str) -> &'a Node {
    map.get(name).unwrap_or(&NULL)
}

/// O mapa de `node`, ou o erro de tipo de destino não suportado. Para as macros.
#[doc(hidden)]
pub fn expect_map<'a>(node: &'a Node, type_name: &str) -> Result<&'a Map> {
    match node {
        Node::Map(map) => Ok(map),
        Node::Null => Err(SerializerError::invalid(
            ErrorKey::CannotBindNull,
            &[type_name.into()],
        )),
        _ => Err(SerializerError::invalid(
            ErrorKey::UnsupportedTargetType,
            &[type_name.into()],
        )),
    }
}

/// O nome de enum de `node`. Para as macros.
#[doc(hidden)]
pub fn expect_name(node: &Node, type_name: &str) -> Result<String> {
    match node {
        Node::Null => Err(SerializerError::invalid(
            ErrorKey::CannotBindNull,
            &[type_name.into()],
        )),
        other => other.scalar_text().ok_or_else(|| {
            SerializerError::invalid(ErrorKey::UnsupportedTargetType, &[type_name.into()])
        }),
    }
}

/// O erro de nome que não é de nenhuma constante. Para as macros.
#[doc(hidden)]
pub fn unknown_name(name: &str, type_name: &str) -> SerializerError {
    SerializerError::invalid(ErrorKey::InvalidValue, &[name.into(), type_name.into()])
}

fn scalar<T>(
    node: &Node,
    type_name: &str,
    convert: fn(&Node) -> std::result::Result<T, String>,
) -> Result<T> {
    match node {
        Node::Null => Err(SerializerError::invalid(
            ErrorKey::CannotBindNull,
            &[type_name.into()],
        )),
        Node::List(_) | Node::Map(_) => Err(SerializerError::invalid(
            ErrorKey::UnsupportedTargetType,
            &[type_name.into()],
        )),
        other => convert(other).map_err(|shown| {
            SerializerError::invalid(
                ErrorKey::InvalidValue,
                &[shown.as_str().into(), type_name.into()],
            )
        }),
    }
}

impl ToJson for Node {
    fn to_json(&self) -> Node {
        self.clone()
    }
}

impl FromJson for Node {
    fn from_json(node: &Node) -> Result<Self> {
        Ok(node.clone())
    }
}

impl ToJson for bool {
    fn to_json(&self) -> Node {
        Node::Bool(*self)
    }
}

impl FromJson for bool {
    fn from_json(node: &Node) -> Result<Self> {
        scalar(node, "bool", scalars::to_bool)
    }
}

macro_rules! numbers {
    ($($type:ty => $convert:path),* $(,)?) => {$(
        impl ToJson for $type {
            fn to_json(&self) -> Node {
                Node::Int(i64::from(*self))
            }
        }
        impl FromJson for $type {
            fn from_json(node: &Node) -> Result<Self> {
                scalar(node, stringify!($type), $convert)
            }
        }
    )*};
}

numbers!(i8 => scalars::to_i8, i16 => scalars::to_i16, i32 => scalars::to_i32, i64 => scalars::to_i64);

macro_rules! unsigned {
    ($($type:ty),*) => {$(
        impl ToJson for $type {
            fn to_json(&self) -> Node {
                Node::integer(&self.to_string())
            }
        }
        impl FromJson for $type {
            fn from_json(node: &Node) -> Result<Self> {
                scalar(node, stringify!($type), |node| {
                    let text = node.scalar_text().unwrap_or_default();
                    text.trim().parse::<$type>().map_err(|_| text)
                })
            }
        }
    )*};
}

unsigned!(u8, u16, u32, u64, usize);

impl ToJson for f64 {
    fn to_json(&self) -> Node {
        Node::Float(*self)
    }
}

impl FromJson for f64 {
    fn from_json(node: &Node) -> Result<Self> {
        scalar(node, "f64", scalars::to_f64)
    }
}

impl ToJson for f32 {
    fn to_json(&self) -> Node {
        Node::Float(f64::from(*self))
    }
}

impl FromJson for f32 {
    fn from_json(node: &Node) -> Result<Self> {
        scalar(node, "f32", scalars::to_f32)
    }
}

impl ToJson for str {
    fn to_json(&self) -> Node {
        Node::Text(self.to_owned())
    }
}

impl ToJson for String {
    fn to_json(&self) -> Node {
        Node::Text(self.clone())
    }
}

impl FromJson for String {
    fn from_json(node: &Node) -> Result<Self> {
        scalar(node, "String", |node| {
            node.scalar_text().ok_or_else(String::new)
        })
    }
}

impl<T: ToJson + ?Sized> ToJson for &T {
    fn to_json(&self) -> Node {
        (**self).to_json()
    }
}

impl<T: ToJson + ?Sized> ToJson for Box<T> {
    fn to_json(&self) -> Node {
        (**self).to_json()
    }
}

impl<T: ToJson + ?Sized> ToJson for Arc<T> {
    fn to_json(&self) -> Node {
        (**self).to_json()
    }
}

impl<T: ToJson> ToJson for Option<T> {
    fn to_json(&self) -> Node {
        self.as_ref().map_or(Node::Null, ToJson::to_json)
    }
}

impl<T: FromJson> FromJson for Option<T> {
    fn from_json(node: &Node) -> Result<Self> {
        match node {
            Node::Null => Ok(None),
            other => T::from_json(other).map(Some),
        }
    }
}

impl<T: ToJson> ToJson for [T] {
    fn to_json(&self) -> Node {
        Node::List(self.iter().map(ToJson::to_json).collect())
    }
}

impl<T: ToJson> ToJson for Vec<T> {
    fn to_json(&self) -> Node {
        self.as_slice().to_json()
    }
}

impl<T: FromJson> FromJson for Vec<T> {
    fn from_json(node: &Node) -> Result<Self> {
        match node {
            Node::List(items) => items.iter().map(T::from_json).collect(),
            Node::Null => Err(SerializerError::invalid(
                ErrorKey::CannotBindNull,
                &["List".into()],
            )),
            _ => Err(SerializerError::invalid(
                ErrorKey::UnsupportedTargetType,
                &["List".into()],
            )),
        }
    }
}

impl<T: ToJson> ToJson for BTreeMap<String, T> {
    fn to_json(&self) -> Node {
        Node::Map(self.iter().map(|(k, v)| (k.clone(), v.to_json())).collect())
    }
}

impl<T: FromJson> FromJson for BTreeMap<String, T> {
    fn from_json(node: &Node) -> Result<Self> {
        expect_map(node, "Map")?
            .iter()
            .map(|(key, value)| Ok((key.to_owned(), T::from_json(value)?)))
            .collect()
    }
}

impl ToJson for dyn Serializer {
    fn to_json(&self) -> Node {
        self.node().clone()
    }
}

/// Liga um `struct` à árvore: um mapa dos campos, na ordem escrita, pelos nomes dos campos (o que o `record` fazia pelos
/// componentes). Todo campo precisa ser [`ToJson`] e [`FromJson`]; `Option` aceita ausência.
///
/// ```
/// use br_commons::json_record;
/// struct Server { host: String, port: i32 }
/// json_record!(Server { host, port });
/// ```
#[macro_export]
macro_rules! json_record {
    ($type:ident { $($field:ident),* $(,)? }) => {
        impl $crate::serializer::ToJson for $type {
            fn to_json(&self) -> $crate::serializer::Node {
                #[allow(unused_mut)]
                let mut map = $crate::serializer::Map::new();
                $(map.insert(stringify!($field), $crate::serializer::ToJson::to_json(&self.$field));)*
                $crate::serializer::Node::Map(map)
            }
        }

        impl $crate::serializer::FromJson for $type {
            fn from_json(node: &$crate::serializer::Node) -> $crate::serializer::Result<Self> {
                let _map = $crate::serializer::bind::expect_map(node, stringify!($type))?;
                Ok($type {
                    $($field: $crate::serializer::FromJson::from_json(
                        $crate::serializer::bind::field(_map, stringify!($field)),
                    )?,)*
                })
            }
        }
    };
}

/// Liga um `enum` sem dados à árvore pelo nome escrito: `json_enum!(Kind { Debit = "DEBIT", Credit = "CREDIT" })`.
/// Gera também `Kind::name(&self)` e `Kind::from_name(&str)`.
#[macro_export]
macro_rules! json_enum {
    ($type:ident { $($variant:ident = $name:literal),* $(,)? }) => {
        impl $type {
            /// O nome da constante.
            pub fn name(&self) -> &'static str {
                match self { $($type::$variant => $name,)* }
            }

            /// A constante de nome `name`; `None` se nenhuma.
            pub fn from_name(name: &str) -> Option<Self> {
                match name { $($name => Some($type::$variant),)* _ => None }
            }
        }

        impl $crate::serializer::ToJson for $type {
            fn to_json(&self) -> $crate::serializer::Node {
                $crate::serializer::Node::Text(self.name().to_owned())
            }
        }

        impl $crate::serializer::FromJson for $type {
            fn from_json(node: &$crate::serializer::Node) -> $crate::serializer::Result<Self> {
                let name = $crate::serializer::bind::expect_name(node, stringify!($type))?;
                $type::from_name(&name)
                    .ok_or_else(|| $crate::serializer::bind::unknown_name(&name, stringify!($type)))
            }
        }
    };
}
