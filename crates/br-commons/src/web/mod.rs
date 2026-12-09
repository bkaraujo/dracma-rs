//! Rotas, JSON e filtros sobre [`crate::protocol::http`] (`br.commons.web`): roteador explícito, servidor web com
//! corpo pelo `consumes` da rota, respostas JSON/HTML/SSE, [`ProblemDetail`] e filtros prontos.
//!
//! Diferenças em relação ao Java:
//!
//! - Sem reflexão, o tipo do corpo não é um `Class<?>`: `request_type` e `response_type` da rota são nomes (para o
//!   OpenAPI), e a leitura é por método (`body_json::<T>()`, `body_text`, `body_form`, `body_multipart`).
//! - O modelo de caminho vira segmentos (sem regex): `{nome}` casa um segmento inteiro.
//! - Sem classpath: [`filter::StaticFiles`] serve recursos embutidos (`include_bytes!`) e/ou um diretório;
//!   páginas de erro de arquivo vêm do disco.
//! - `Browser` é um cliente em processo (sem socket) para testes; `Document` monta a página completa.
//! - Conexões são atendidas por um [`pool::ThreadPool`].

pub mod browser;
pub mod document;
pub mod filter;
pub mod form;
pub mod pool;
pub mod problem;
pub mod request;
pub mod response;
pub mod route;
pub mod router;
pub mod server;
pub mod ui;

pub use browser::{Browser, Page};
pub use document::Document;
pub use form::Form;
pub use problem::ProblemDetail;
pub use request::WebRequest;
pub use response::WebResponse;
pub use route::{Route, RouteHandler};
pub use router::{Match, Router};
pub use server::{WebResource, WebServer, WebServerBuilder};

#[cfg(test)]
mod tests;
