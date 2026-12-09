//! Uma página completa: doctype, `<head>` (título, `charset`, folhas de estilo, scripts) e `<body>`.

use super::response::WebResponse;
use crate::lang::html::dialect::{Dialect, Html5Dialect};
use crate::lang::html::html5::{
    Node, body, head, href, html, lang, link, rel, script, src, text, title,
};
use crate::lang::htmx::htmx_script;
use crate::locale::{Locale, Text};
use crate::protocol::http::{Response, Status};

/// Monta a página; `render` dá o texto e `response` a resposta HTML.
pub struct Document<D: Dialect = Html5Dialect> {
    dialect: D,
    title: Text,
    lang: String,
    head: Vec<Node>,
    body: Vec<Node>,
}

impl Document<Html5Dialect> {
    /// Uma página HTML 5 com `title`, no idioma do processo.
    pub fn new(title: &Text) -> Self {
        Self::with_dialect(Html5Dialect, title)
    }
}

impl<D: Dialect> Document<D> {
    /// Uma página do `dialect`.
    pub fn with_dialect(dialect: D, title: &Text) -> Self {
        Self {
            dialect,
            title: title.clone(),
            lang: Locale::current().tag().to_owned(),
            head: Vec::new(),
            body: Vec::new(),
        }
    }

    /// Troca o idioma (`lang` de `<html>`).
    #[must_use]
    pub fn lang(mut self, tag: &str) -> Self {
        self.lang = tag.to_owned();
        self
    }

    /// Acrescenta uma folha de estilo local.
    #[must_use]
    pub fn stylesheet(mut self, url: &str) -> Self {
        self.head.push(link((rel("stylesheet"), href(url))));
        self
    }

    /// Acrescenta um `<script src>`.
    #[must_use]
    pub fn script(mut self, url: &str) -> Self {
        self.head.push(script(src(url)));
        self
    }

    /// Acrescenta o htmx embutido (sirva-o com o filtro `HtmxScript`).
    #[must_use]
    pub fn htmx(mut self) -> Self {
        self.head.push(htmx_script());
        self
    }

    /// Acrescenta um nó ao `<head>`.
    #[must_use]
    pub fn in_head(mut self, node: Node) -> Self {
        self.head.push(node);
        self
    }

    /// Acrescenta um nó ao `<body>`.
    #[must_use]
    pub fn content(mut self, node: Node) -> Self {
        self.body.push(node);
        self
    }

    /// O texto da página, com doctype.
    pub fn render(&self) -> String {
        let page = html((
            lang(&self.lang),
            head((
                self.dialect.meta_charset("UTF-8"),
                title(text(&self.title)),
                self.head.clone(),
            )),
            body(self.body.clone()),
        ));
        self.dialect.document(&page)
    }

    /// A página como resposta HTML de `status`.
    pub fn response(&self, status: Status) -> Response {
        WebResponse::html(status, &self.render())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lang::html::html5::{h1, p};
    use crate::protocol::http::MediaType;

    #[test]
    fn renders_a_full_page_and_a_response() {
        let page = Document::new(&Text::data("A & B"))
            .lang("en-US")
            .stylesheet("/static/app.css")
            .htmx()
            .content(h1(text(&Text::data("Oi"))))
            .content(p(()));
        assert_eq!(
            page.render(),
            "<!DOCTYPE html><html lang=\"en-US\"><head><meta charset=\"UTF-8\"><title>A &amp; B</title>\
             <link rel=\"stylesheet\" href=\"/static/app.css\">\
             <script src=\"/br/commons/lang/htmx/2.0.11.min.js\"></script></head><body><h1>Oi</h1><p></p></body></html>"
        );
        let response = page.response(Status::OK);
        assert_eq!(response.get_media_type(), Some(MediaType::TextHtml));
        assert!(
            Document::new(&Text::data("x"))
                .render()
                .contains("lang=\"pt-BR\"")
        );
    }
}
