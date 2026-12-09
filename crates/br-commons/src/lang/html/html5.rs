//! O HTML 5: a DSL comum mais os elementos e atributos só dele, e o [`Html5Dialect`].
//!
//! `use br_commons::lang::html::html5::*;` traz a versão inteira.

pub use super::dialect::{Dialect, Html5Dialect};
pub use super::dsl::*;
pub use super::keywords::*;
pub use super::node::*;

use super::node::build;
use crate::locale::Text;
use std::fmt::Display;

macro_rules! elements {
    ($($name:ident $tag:literal),+ $(,)?) => {
        $(
            #[doc = concat!("`<", $tag, ">` (HTML 5).")]
            pub fn $name(content: impl IntoContent) -> Node { build($tag, content) }
        )+
    };
}

macro_rules! value_attributes {
    ($($name:ident $attribute:literal),+ $(,)?) => {
        $(
            #[doc = concat!("`", $attribute, "=\"valor\"` (HTML 5).")]
            pub fn $name(value: impl Display) -> Attribute {
                Attribute::trusted($attribute, Some(value.to_string()))
            }
        )+
    };
}

macro_rules! flag_attributes {
    ($($name:ident $attribute:literal),+ $(,)?) => {
        $(
            #[doc = concat!("`", $attribute, "` (atributo booleano, HTML 5).")]
            pub fn $name() -> Attribute { Attribute::trusted($attribute, None) }
        )+
    };
}

elements! {
    article "article", aside "aside", audio "audio", bdi "bdi", canvas "canvas", data "data",
    datalist "datalist", details "details", dialog "dialog", embed "embed",
    figcaption "figcaption", figure "figure", footer "footer", header "header", hgroup "hgroup",
    iframe "iframe", main "main", mark "mark", menu "menu", meter "meter", nav "nav",
    output "output", picture "picture", progress "progress", rp "rp", rt "rt", ruby "ruby",
    s "s", search "search", section "section", slot "slot", source "source", summary "summary",
    svg "svg", template "template", time "time", track "track", u "u", video "video", wbr "wbr",
    path "path",
}

value_attributes! {
    allow "allow", aria_controls "aria-controls", aria_current "aria-current",
    aria_describedby "aria-describedby", aria_expanded "aria-expanded",
    aria_labelledby "aria-labelledby", autocomplete "autocomplete", d "d", download "download",
    fill "fill", formaction "formaction", list "list", max "max", min "min",
    minlength "minlength", nonce "nonce", pattern "pattern", role "role", sandbox "sandbox",
    sizes "sizes", srcdoc "srcdoc", srclang "srclang", srcset "srcset", start "start",
    step "step", target "target", view_box "viewBox", wrap "wrap", poster "poster",
    preload "preload", integrity "integrity", crossorigin "crossorigin", loading "loading",
}

flag_attributes! {
    async_ "async", autofocus "autofocus", autoplay "autoplay", controls "controls",
    formnovalidate "formnovalidate", hidden "hidden", inert "inert", loop_ "loop", muted "muted",
    novalidate "novalidate", open "open", playsinline "playsinline", required "required",
    reversed "reversed",
}

/// `placeholder="texto"`.
pub fn placeholder(value: &Text) -> Attribute {
    Attribute::trusted("placeholder", Some(value.value().to_owned()))
}

/// `aria-label="texto"`.
pub fn aria_label(value: &Text) -> Attribute {
    Attribute::trusted("aria-label", Some(value.value().to_owned()))
}

/// `aria-hidden="true|false"`.
pub fn aria_hidden(hidden: bool) -> Attribute {
    Attribute::trusted("aria-hidden", Some(hidden.to_string()))
}

/// `data-<name>="valor"`.
///
/// # Errors
/// `name` inválido para um atributo.
pub fn data_attr(name: &str, value: &str) -> Result<Attribute, String> {
    Attribute::new(&format!("data-{name}"), Some(value))
}

/// `form="id"` num controle fora do `<form>`.
pub fn form_attr(id: &str) -> Attribute {
    Attribute::trusted("form", Some(id.to_owned()))
}

/// Doctype do dialeto mais o HTML renderizado de `root`.
pub fn document(root: &Node) -> String {
    Html5Dialect.document(root)
}
