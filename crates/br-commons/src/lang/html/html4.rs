//! O HTML 4.01 Strict: a DSL comum mais os poucos elementos e atributos só dele, e o [`Html4Dialect`].
//!
//! `use br_commons::lang::html::html4::*;` traz a versão inteira.

pub use super::dialect::{Dialect, Html4Dialect};
pub use super::dsl::*;
pub use super::keywords::*;
pub use super::node::*;

use super::node::build;
use crate::locale::Text;
use std::fmt::Display;

macro_rules! elements {
    ($($name:ident $tag:literal),+ $(,)?) => {
        $(
            #[doc = concat!("`<", $tag, ">` (HTML 4).")]
            pub fn $name(content: impl IntoContent) -> Node { build($tag, content) }
        )+
    };
}

macro_rules! value_attributes {
    ($($name:ident $attribute:literal),+ $(,)?) => {
        $(
            #[doc = concat!("`", $attribute, "=\"valor\"` (HTML 4).")]
            pub fn $name(value: impl Display) -> Attribute {
                Attribute::trusted($attribute, Some(value.to_string()))
            }
        )+
    };
}

elements! { acronym "acronym", big "big", param "param", tt "tt" }

value_attributes! {
    align "align", axis "axis", border "border", cellpadding "cellpadding",
    cellspacing "cellspacing", frame "frame", rules "rules", valign "valign",
}

/// `summary="texto"` de `table`.
pub fn summary_attr(value: &Text) -> Attribute {
    Attribute::trusted("summary", Some(value.value().to_owned()))
}

/// Doctype do dialeto mais o HTML renderizado de `root`.
pub fn document(root: &Node) -> String {
    Html4Dialect.document(root)
}
