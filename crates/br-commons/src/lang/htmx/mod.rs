//! Suporte a htmx (`br.commons.lang.Htmx` e `br.commons.lang.htmx`): atributos `hx-*` como DSL ao lado da DSL
//! HTML, e leitura/escrita dos cabeçalhos `HX-*`. Depende de [`crate::lang::html`] e de [`crate::protocol::http`];
//! nenhum deles depende deste módulo, e ele não conhece [`crate::web`].
//!
//! Referência: <https://htmx.org/reference/>
//!
//! Diferenças em relação ao Java: `hx_vals`/`hx_headers` recebem um [`Node`](crate::serializer::Node) (a árvore
//! JSON) ou qualquer [`ToJson`](crate::serializer::ToJson), e `HtmxResponse` embrulha o
//! [`Response`](crate::protocol::http::Response) por valor (termine com `into_response()`).

pub mod request;
pub mod response;
pub mod script;
pub mod swap;

pub use request::HtmxRequest;
pub use response::HtmxResponse;
pub use script::{HtmxScript, htmx_script};
pub use swap::{HxSwap, HxSync, ScrollEdge, SwapSpec};

use crate::lang::html::node::{Attribute, IntoContent, Node, build};
use crate::lang::json;
use crate::locale::Text;
use crate::serializer::ToJson;

fn attribute(name: &str, value: impl Into<String>) -> Attribute {
    Attribute::trusted(name, Some(value.into()))
}

fn flag(name: &str) -> Attribute {
    Attribute::trusted(name, None)
}

macro_rules! url_attributes {
    ($($name:ident $attribute:literal),+ $(,)?) => {
        $(
            #[doc = concat!("`", $attribute, "=\"url\"`.")]
            pub fn $name(url: &str) -> Attribute { attribute($attribute, url) }
        )+
    };
}

macro_rules! text_attributes {
    ($($name:ident $attribute:literal),+ $(,)?) => {
        $(
            #[doc = concat!("`", $attribute, "=\"valor\"` (o texto vai ao navegador como está).")]
            pub fn $name(value: &str) -> Attribute { attribute($attribute, value) }
        )+
    };
}

url_attributes! {
    hx_get "hx-get", hx_post "hx-post", hx_put "hx-put", hx_patch "hx-patch", hx_delete "hx-delete",
    hx_push_url_to "hx-push-url", hx_replace_url_to "hx-replace-url",
}

text_attributes! {
    hx_trigger "hx-trigger", hx_include "hx-include", hx_request "hx-request", hx_target "hx-target",
    hx_select "hx-select", hx_select_oob "hx-select-oob", hx_indicator "hx-indicator",
    hx_disabled_elt "hx-disabled-elt", hx_ext "hx-ext", hx_disinherit "hx-disinherit",
    hx_inherit "hx-inherit",
}

/// `hx-vals` com os valores em JSON.
pub fn hx_vals<T: ToJson + ?Sized>(values: &T) -> Attribute {
    attribute(
        "hx-vals",
        json::write(values).unwrap_or_else(|_| "{}".to_owned()),
    )
}

/// `hx-headers` com os cabeçalhos em JSON.
pub fn hx_headers<T: ToJson + ?Sized>(headers: &T) -> Attribute {
    attribute(
        "hx-headers",
        json::write(headers).unwrap_or_else(|_| "{}".to_owned()),
    )
}

/// `hx-params="*"`.
pub fn hx_params_all() -> Attribute {
    attribute("hx-params", "*")
}

/// `hx-params="none"`.
pub fn hx_params_none() -> Attribute {
    attribute("hx-params", "none")
}

/// `hx-params="a,b"`.
pub fn hx_params(names: &[&str]) -> Attribute {
    attribute("hx-params", names.join(","))
}

/// `hx-params="not a,b"`.
pub fn hx_params_except(names: &[&str]) -> Attribute {
    attribute("hx-params", format!("not {}", names.join(",")))
}

/// `hx-encoding="multipart/form-data"`.
pub fn hx_encoding_multipart() -> Attribute {
    attribute("hx-encoding", "multipart/form-data")
}

/// `hx-validate="true"`.
pub fn hx_validate() -> Attribute {
    attribute("hx-validate", "true")
}

/// `hx-swap` com um estilo simples.
pub fn hx_swap(style: HxSwap) -> Attribute {
    attribute("hx-swap", style.token())
}

/// `hx-swap` com modificadores.
pub fn hx_swap_spec(spec: &SwapSpec) -> Attribute {
    attribute("hx-swap", spec.token())
}

/// `hx-swap-oob="true"`.
pub fn hx_swap_oob() -> Attribute {
    attribute("hx-swap-oob", "true")
}

/// `hx-swap-oob="<estilo>"`.
pub fn hx_swap_oob_style(style: HxSwap) -> Attribute {
    attribute("hx-swap-oob", style.token())
}

/// `hx-swap-oob="<estilo>:<seletor>"`.
pub fn hx_swap_oob_at(style: HxSwap, selector: &str) -> Attribute {
    attribute("hx-swap-oob", format!("{}:{selector}", style.token()))
}

/// `hx-preserve`.
pub fn hx_preserve() -> Attribute {
    flag("hx-preserve")
}

/// `hx-push-url="true|false"`.
pub fn hx_push_url(push: bool) -> Attribute {
    attribute("hx-push-url", push.to_string())
}

/// `hx-replace-url="true|false"`.
pub fn hx_replace_url(replace: bool) -> Attribute {
    attribute("hx-replace-url", replace.to_string())
}

/// `hx-history="false"`.
pub fn hx_history_off() -> Attribute {
    attribute("hx-history", "false")
}

/// `hx-history-elt`.
pub fn hx_history_elt() -> Attribute {
    flag("hx-history-elt")
}

/// `hx-confirm`: a pergunta é texto de interface, logo um [`Text`].
pub fn hx_confirm(question: &Text) -> Attribute {
    attribute("hx-confirm", question.value())
}

/// `hx-prompt`: a pergunta é texto de interface, logo um [`Text`].
pub fn hx_prompt(question: &Text) -> Attribute {
    attribute("hx-prompt", question.value())
}

/// `hx-boost="true|false"`.
pub fn hx_boost(boost: bool) -> Attribute {
    attribute("hx-boost", boost.to_string())
}

/// `hx-sync="<seletor>:<estratégia>"`.
pub fn hx_sync(selector: &str, strategy: HxSync) -> Attribute {
    attribute("hx-sync", format!("{selector}:{}", strategy.token()))
}

/// `hx-on:<evento>="js"`; recebe **JavaScript**: nunca concatene dado do usuário.
///
/// # Errors
/// O nome do evento faz um nome de atributo inválido.
pub fn hx_on(event: &str, script: &str) -> Result<Attribute, String> {
    Attribute::new(&format!("hx-on:{event}"), Some(script))
}

/// `hx-on::<evento>="js"` (eventos `htmx:`); recebe **JavaScript**.
///
/// # Errors
/// O nome do evento faz um nome de atributo inválido.
pub fn hx_on_htmx(event: &str, script: &str) -> Result<Attribute, String> {
    Attribute::new(&format!("hx-on::{event}"), Some(script))
}

/// `hx-disable`.
pub fn hx_disable() -> Attribute {
    flag("hx-disable")
}

/// O elemento `<hx-partial>`: um comando de swap no corpo da resposta.
pub fn hx_partial(content: impl IntoContent) -> Node {
    build("hx-partial", content)
}

#[cfg(test)]
mod tests;
