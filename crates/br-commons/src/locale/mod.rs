//! Idioma e mensagens (`br.commons.locale`): `l10n` escolhe o idioma, `i18n` traduz.
//!
//! Os `.properties` (pt-BR e en-US) são embutidos com `include_str!`. No lugar do `ResourceBundle` e do proxy
//! dinâmico do Java, que não existem aqui: cada pacote de mensagens declara sua lista de [`bundle::Message`], e
//! [`bundle::Bundle::of`] a confere com o arquivo (chave faltando, placeholder sem parâmetro, chave órfã).

pub mod bundle;
pub mod errors;
pub mod formats;
pub mod i18n;
pub mod l10n;
pub mod text;

pub use bundle::{Bundle, Message};
pub use errors::{ErrorKey, Errors};
pub use formats::{Formats, Value};
pub use l10n::Locale;
pub use text::Text;
