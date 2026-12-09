//! Os cabeçalhos `HX-*` da requisição (`HtmxRequest`). São controlados pelo cliente: nunca use para autorização.

use crate::protocol::http::Request;

/// Lê os cabeçalhos do htmx de uma requisição.
pub struct HtmxRequest<'a> {
    request: &'a Request,
}

impl<'a> HtmxRequest<'a> {
    /// Cabeçalhos a pôr em `Vary` se a resposta muda conforme eles e há cache.
    pub const VARY: &'static str = "HX-Request, HX-Boosted, HX-History-Restore-Request";

    /// Lê de `request`.
    pub fn of(request: &'a Request) -> Self {
        Self { request }
    }

    fn flag(&self, header: &str) -> bool {
        self.request.header(header) == Some("true")
    }

    fn value(&self, header: &str) -> Option<&'a str> {
        self.request.header(header)
    }

    /// `HX-Request`.
    pub fn is_htmx(&self) -> bool {
        self.flag("HX-Request")
    }

    /// `HX-Boosted`.
    pub fn boosted(&self) -> bool {
        self.flag("HX-Boosted")
    }

    /// `HX-History-Restore-Request`.
    pub fn history_restore(&self) -> bool {
        self.flag("HX-History-Restore-Request")
    }

    /// `hx-boost`: devolva só título e `<main>`.
    pub fn navigation(&self) -> bool {
        self.boosted() && !self.history_restore()
    }

    /// htmx pediu uma parte da página (nem boosted, nem history restore).
    pub fn fragment(&self) -> bool {
        self.is_htmx() && !self.boosted() && !self.history_restore()
    }

    /// `HX-Current-URL`.
    pub fn current_url(&self) -> Option<&'a str> {
        self.value("HX-Current-URL")
    }

    /// `HX-Prompt`.
    pub fn prompt(&self) -> Option<&'a str> {
        self.value("HX-Prompt")
    }

    /// `HX-Target`.
    pub fn target(&self) -> Option<&'a str> {
        self.value("HX-Target")
    }

    /// `HX-Trigger`.
    pub fn trigger(&self) -> Option<&'a str> {
        self.value("HX-Trigger")
    }

    /// `HX-Trigger-Name`.
    pub fn trigger_name(&self) -> Option<&'a str> {
        self.value("HX-Trigger-Name")
    }
}
