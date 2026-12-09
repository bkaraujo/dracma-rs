//! DSL HTML 4/5 tipada, com escape e formulários (`br.commons.lang.html`, `Html4`, `Html5`).
//!
//! Monta HTML por funções que devolvem [`Node`]; renderizar escapa todo texto e valor de atributo. Formulários
//! declarados uma vez ([`form::FieldSpec`]) servem para renderizar e para validar no servidor.
//!
//! ```
//! use br_commons::lang::html::html5::*;
//! use br_commons::locale::Text;
//!
//! let page = document(&html((
//!     lang("pt-BR"),
//!     head(title(text(&Text::data("Olá")))),
//!     body(p(text(&Text::data("a < b")))),
//! )));
//! assert!(page.ends_with("<p>a &lt; b</p></body></html>"));
//! ```
//!
//! Diferenças em relação ao Java:
//!
//! - Sem sobrecarga: o conteúdo de um elemento é um [`node::IntoContent`] (um item, `()`, `Option`, `Vec` ou uma
//!   tupla de até dez), e atributo e elemento de mesmo nome são separados por `_attr` (veja [`dsl`]).
//! - `html4` e `html5` são módulos com a versão inteira (`use ...::html5::*`); o dialeto é um [`dialect::Dialect`].
//! - O `pattern` dos campos roda num [`regex`] mínimo próprio; números, num decimal exato.
//! - Dos enums de atributo, só os comuns às duas versões ([`keywords`]); os do HTML 5 (`loading`, `crossorigin`...)
//!   entram como texto.
//! - Nome de tag e atributo livres são validados e devolvem `Result` (no Java, lançavam `IllegalArgumentException`).

pub mod dialect;
pub mod dsl;
pub mod form;
pub mod html4;
pub mod html5;
pub mod keywords;
pub mod node;
pub mod regex;

pub use dialect::{Dialect, Html4Dialect, Html5Dialect};
pub use node::{Attribute, Content, Element, IntoContent, Node};

#[cfg(test)]
mod tests;
