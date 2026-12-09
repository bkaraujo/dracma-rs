//! HTTP/1.1 sobre `std::net` (`br.commons.protocol.http`): a camada pura, sem roteamento, JSON nem formato de erro
//! (isso é [`crate::web`], que depende deste pacote, nunca o contrário). Também não conhece `lang` nem `serializer`.
//!
//! Diferenças em relação ao Java (`com.sun.net.httpserver`):
//!
//! - Cada conexão atende uma requisição e fecha (`Connection: close`); não há keep-alive.
//! - Exceção é pânico: um pânico no handler ou em filtro vira `on_failure`.
//! - O MDC do log (`requestId`, `clientRequestId`) vale para a thread que atende a requisição.
//! - Há um cliente ([`client::HttpClient`]), novo em relação ao Java.

pub mod client;
pub mod cookie;
pub mod media;
pub mod message;
pub mod method;
pub mod multipart;
pub mod server;
pub mod session;
pub mod status;
mod wire;

pub use client::{ClientResponse, HttpClient};
pub use cookie::Cookie;
pub use media::MediaType;
pub use message::{Request, Response};
pub use method::Method;
pub use multipart::{Limits, Multipart, UploadedFile};
pub use server::{Filter, Handler, HttpServer};
pub use session::HttpSession;
pub use status::Status;

#[cfg(test)]
mod tests;
