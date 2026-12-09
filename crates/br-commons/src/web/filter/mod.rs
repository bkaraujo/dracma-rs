//! Filtros prontos (`br.commons.web.filter`). Só veem o vocabulário comum e `protocol::http`, nunca o roteador.

pub mod error_pages;
pub mod request_logging;
pub mod static_files;

pub use error_pages::{ErrorPage, ErrorPages};
pub use request_logging::RequestLoggingFilter;
pub use static_files::StaticFiles;
