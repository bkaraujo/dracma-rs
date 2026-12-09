//! Páginas de erro para navegadores (`br.commons.web.filter.ErrorPages`).
//!
//! Só vale se `Accept` contém `text/html` (navegação); API, `fetch` e HTMX seguem com `ProblemDetail`. Resposta já
//! HTML ou em fluxo passa intacta. Troca só o corpo: status, cabeçalhos (ex.: `Allow`) e cookies originais ficam.
//! Pânico na cadeia com página 500 registrada: loga e devolve a página; sem página, segue o pânico (`on_failure`).

use crate::locale::{ErrorKey, Errors, Locale};
use crate::protocol::http::{Filter, MediaType, Request, Response, Status};
use crate::strings;
use crate::web::WebResponse;
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, PoisonError, RwLock};

/// A página de um status: recebe a requisição e o status e devolve o HTML.
pub type ErrorPage = Arc<dyn Fn(&Request, &Status) -> String + Send + Sync>;

/// O registro status → página, e o filtro que as aplica. Vazio por padrão; congelado no `start()`.
#[derive(Default)]
pub struct ErrorPages {
    pages: RwLock<HashMap<u16, ErrorPage>>,
    frozen: AtomicBool,
}

impl ErrorPages {
    /// Um registro vazio.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registra a página de `status`.
    ///
    /// # Errors
    /// Registro congelado (o servidor já subiu).
    pub fn register(&self, status: &Status, page: ErrorPage) -> Result<(), String> {
        if self.frozen.load(Ordering::SeqCst) {
            return Err(Errors::message(ErrorKey::ErrorPagesFrozen, &[])
                .value()
                .to_owned());
        }
        self.pages
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(status.code(), page);
        Ok(())
    }

    /// Registra a página de `status` lida uma vez de um arquivo.
    ///
    /// # Errors
    /// Arquivo ausente ou ilegível, ou registro congelado.
    pub fn register_file(&self, status: &Status, file: &Path) -> Result<(), String> {
        let name = file.display().to_string();
        let html = std::fs::read_to_string(file).map_err(|error| {
            let key = if error.kind() == std::io::ErrorKind::NotFound {
                return Errors::message(ErrorKey::ErrorPageNotFound, &[name.as_str().into()])
                    .value()
                    .to_owned();
            } else {
                ErrorKey::ErrorPageReadFailed
            };
            Errors::message(key, &[name.as_str().into(), error.to_string().into()])
                .value()
                .to_owned()
        })?;
        self.register(status, Arc::new(move |_, _| html.clone()))
    }

    /// As páginas embutidas para 404 e 500.
    ///
    /// # Errors
    /// Registro congelado.
    pub fn defaults(&self) -> Result<(), String> {
        let page: ErrorPage = Arc::new(builtin);
        self.register(&Status::NOT_FOUND, Arc::clone(&page))?;
        self.register(&Status::INTERNAL_SERVER_ERROR, page)
    }

    /// Recusa registros daqui em diante.
    pub fn freeze(&self) {
        self.frozen.store(true, Ordering::SeqCst);
    }

    fn page(&self, code: u16) -> Option<ErrorPage> {
        self.pages
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&code)
            .cloned()
    }

    fn is_empty(&self) -> bool {
        self.pages
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .is_empty()
    }
}

fn accepts_html(request: &Request) -> bool {
    request
        .header("Accept")
        .is_some_and(|accept| strings::lower(accept).contains("text/html"))
}

fn render(
    page: &ErrorPage,
    request: &Request,
    status: &Status,
    original: Option<&Response>,
) -> Response {
    let mut response = WebResponse::html(status.clone(), &page(request, status));
    if let Some(original) = original {
        for (name, value) in original.headers() {
            if !name.eq_ignore_ascii_case("Content-Type")
                && !name.eq_ignore_ascii_case("Content-Length")
            {
                response = response.header(name, value);
            }
        }
        for cookie in original.cookies() {
            response = response.cookie(cookie.clone());
        }
    }
    response
}

impl Filter for ErrorPages {
    fn apply(&self, request: &Request, next: &dyn Fn(&Request) -> Response) -> Response {
        if self.is_empty() || !accepts_html(request) {
            return next(request);
        }
        let response = match catch_unwind(AssertUnwindSafe(|| next(request))) {
            Ok(response) => response,
            Err(payload) => {
                let Some(page) = self.page(Status::INTERNAL_SERVER_ERROR.code()) else {
                    resume_unwind(payload);
                };
                crate::error!("Fatal error dispatching {}", request.path());
                return render(&page, request, &Status::INTERNAL_SERVER_ERROR, None);
            }
        };
        if response.is_streaming() || response.get_media_type() == Some(MediaType::TextHtml) {
            return response;
        }
        match self.page(response.get_status().code()) {
            Some(page) => render(&page, request, response.get_status(), Some(&response)),
            None => response,
        }
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn builtin(_request: &Request, status: &Status) -> String {
    format!(
        "<!doctype html>\n<html lang=\"{lang}\">\n<head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{code} {name}</title>\n<style>body{{font-family:system-ui,sans-serif;display:grid;place-items:center;min-height:100vh;margin:0;background:#f6f6f6;color:#222}}main{{text-align:center;padding:16px}}h1{{font-size:4rem;margin:0}}a{{color:#0b5cad}}</style></head>\n<body><main><h1>{code}</h1><p>{description}</p><p><a href=\"/\">{back}</a></p></main></body>\n</html>\n",
        lang = Locale::current().tag(),
        code = status.code(),
        name = escape(status.name()),
        description = escape(&status.description()),
        back = escape(Errors::message(ErrorKey::ErrorPageBackHome, &[]).value()),
    )
}
