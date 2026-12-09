//! A DSL comum ao HTML 4 e ao 5: um `fn` por elemento e por atributo.
//!
//! Nomes que colidem com Rust ou entre elemento e atributo: `class` é [`cls`], `for` é [`html_for`], `http-equiv` é
//! [`http_equiv`], `type` é [`type_`]; o atributo que divide o nome com um elemento leva `_attr`
//! ([`title_attr`], [`label_attr`], [`abbr_attr`], [`cite_attr`], [`style_attr`], [`form_attr`], [`data_attr`]).
//! Atributos lidos por pessoas recebem [`Text`]: `title_attr`, `alt`, `label_attr`, `abbr_attr` (HTML 5:
//! `placeholder`, `aria_label`).

use super::keywords::{
    AreaShape, ButtonType, CellScope, Direction, FormEnctype, FormMethod, Keyword,
};
use super::node::{Attribute, IntoContent, Node, build};
use crate::locale::Text;
use std::fmt::Display;

macro_rules! elements {
    ($($name:ident $tag:literal),+ $(,)?) => {
        $(
            #[doc = concat!("`<", $tag, ">`.")]
            pub fn $name(content: impl IntoContent) -> Node { build($tag, content) }
        )+
    };
}

macro_rules! value_attributes {
    ($($name:ident $attribute:literal),+ $(,)?) => {
        $(
            #[doc = concat!("`", $attribute, "=\"valor\"`.")]
            pub fn $name(value: impl Display) -> Attribute {
                Attribute::trusted($attribute, Some(value.to_string()))
            }
        )+
    };
}

macro_rules! flag_attributes {
    ($($name:ident $attribute:literal),+ $(,)?) => {
        $(
            #[doc = concat!("`", $attribute, "` (atributo booleano).")]
            pub fn $name() -> Attribute { Attribute::trusted($attribute, None) }
        )+
    };
}

macro_rules! text_attributes {
    ($($name:ident $attribute:literal),+ $(,)?) => {
        $(
            #[doc = concat!("`", $attribute, "=\"texto\"`: texto lido por pessoas, então um [`Text`].")]
            pub fn $name(value: &Text) -> Attribute {
                Attribute::trusted($attribute, Some(value.value().to_owned()))
            }
        )+
    };
}

macro_rules! keyword_attributes {
    ($($name:ident $attribute:literal $kind:ident),+ $(,)?) => {
        $(
            #[doc = concat!("`", $attribute, "` com um valor enumerado.")]
            pub fn $name(value: $kind) -> Attribute {
                Attribute::trusted($attribute, Some(value.token().to_owned()))
            }
        )+
    };
}

elements! {
    a "a", abbr "abbr", address "address", area "area", b "b", base "base", bdo "bdo",
    blockquote "blockquote", body "body", br "br", button "button", caption "caption", cite "cite",
    code "code", col "col", colgroup "colgroup", dd "dd", del "del", dfn "dfn", div "div", dl "dl",
    dt "dt", em "em", fieldset "fieldset", form "form", h1 "h1", h2 "h2", h3 "h3", h4 "h4",
    h5 "h5", h6 "h6", head "head", hr "hr", html "html", i "i", img "img", input "input",
    ins "ins", kbd "kbd", label "label", legend "legend", li "li", link "link", map "map",
    meta "meta", noscript "noscript", object "object", ol "ol", optgroup "optgroup",
    option "option", p "p", pre "pre", q "q", samp "samp", script "script", select "select",
    small "small", span "span", strong "strong", style "style", sub "sub", sup "sup",
    table "table", tbody "tbody", td "td", textarea "textarea", tfoot "tfoot", th "th",
    thead "thead", title "title", tr "tr", ul "ul", var "var",
}

value_attributes! {
    accept "accept", accept_charset "accept-charset", accesskey "accesskey", action "action",
    charset "charset", cls "class", cols "cols", colspan "colspan", content_attr "content",
    coords "coords", datetime "datetime", headers "headers", height "height", href "href",
    hreflang "hreflang", html_for "for", http_equiv "http-equiv", id "id", lang "lang",
    maxlength "maxlength", media "media", name "name", rel "rel", rows "rows", rowspan "rowspan",
    size "size", src "src", tabindex "tabindex", type_ "type", usemap "usemap", value "value",
    width "width", cite_attr "cite", style_attr "style",
}

flag_attributes! {
    checked "checked", defer "defer", disabled "disabled", ismap "ismap", multiple "multiple",
    readonly "readonly", selected "selected",
}

text_attributes! {
    title_attr "title", alt "alt", label_attr "label", abbr_attr "abbr",
}

keyword_attributes! {
    method "method" FormMethod, button_type "type" ButtonType, dir "dir" Direction,
    enctype "enctype" FormEnctype, shape "shape" AreaShape, scope "scope" CellScope,
}
