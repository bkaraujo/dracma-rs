//! Respostas prontas (`br.commons.web.WebResponse`).

use super::problem::ProblemDetail;
use crate::json_record;
use crate::lang::json;
use crate::protocol::http::{MediaType, Response, Status};
use crate::serializer::ToJson;
use std::io::Write;

struct ProblemBody {
    status: i32,
    title: String,
    detail: String,
    key: Option<String>,
}
json_record!(ProblemBody {
    status,
    title,
    detail,
    key
});

/// Fábricas de resposta: JSON, HTML, redirecionamento, problema e SSE.
pub struct WebResponse;

impl WebResponse {
    /// `status` com `body` em JSON.
    pub fn json<T: ToJson + ?Sized>(status: Status, body: &T) -> Response {
        match json::write(body) {
            Ok(text) => Response::with_body(status, text).media_type(MediaType::ApplicationJson),
            Err(error) => {
                crate::error!("Could not write the response body: {error}");
                Self::internal_server_error()
            }
        }
    }

    /// `200` com `body` em JSON.
    pub fn ok<T: ToJson + ?Sized>(body: &T) -> Response {
        Self::json(Status::OK, body)
    }

    /// `201` com `body` em JSON.
    pub fn created<T: ToJson + ?Sized>(body: &T) -> Response {
        Self::json(Status::CREATED, body)
    }

    /// Uma página ou fragmento HTMX.
    pub fn html(status: Status, html: &str) -> Response {
        Response::with_body(status, html).media_type(MediaType::TextHtml)
    }

    /// `303 See Other` (post/redirect/get).
    pub fn redirect(location: &str) -> Response {
        Response::status(Status::SEE_OTHER).header("Location", location)
    }

    /// `204`.
    pub fn no_content() -> Response {
        Response::no_content()
    }

    /// O `ProblemDetail` como JSON, com o status dele.
    pub fn problem(problem: &ProblemDetail) -> Response {
        Self::json(
            problem.status.clone(),
            &ProblemBody {
                status: i32::from(problem.status.code()),
                title: problem.title.clone(),
                detail: problem.detail.clone(),
                key: problem.key.clone(),
            },
        )
    }

    /// `500` com o problema padrão.
    pub fn internal_server_error() -> Response {
        Self::problem(&ProblemDetail::of(Status::INTERNAL_SERVER_ERROR))
    }

    /// Fluxo SSE (`text/event-stream`).
    pub fn event_stream(writer: impl FnOnce(&mut dyn Write) + Send + 'static) -> Response {
        Response::stream(writer)
            .media_type(MediaType::TextEventStream)
            .header("Cache-Control", "no-cache")
            .header("Connection", "keep-alive")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn problem_title_comes_from_the_status_and_the_wire_carries_the_number() {
        let response = WebResponse::problem(&ProblemDetail::with_key(
            Status::CONFLICT,
            "detalhe",
            "order.conflict",
        ));
        assert_eq!(response.get_status(), &Status::CONFLICT);
        assert_eq!(response.get_media_type(), Some(MediaType::ApplicationJson));
        let body = String::from_utf8(response.body().to_vec()).unwrap();
        assert!(body.contains("\"status\":409"), "{body}");
        assert!(body.contains("\"title\":\"Conflict\""), "{body}");
        assert!(body.contains("\"key\":\"order.conflict\""), "{body}");
    }

    #[test]
    fn html_and_redirect_responses() {
        let page = WebResponse::html(Status::OK, "<p>oi</p>");
        assert_eq!(page.get_media_type(), Some(MediaType::TextHtml));
        let redirect = WebResponse::redirect("/orders");
        assert_eq!(redirect.get_status(), &Status::SEE_OTHER);
        assert_eq!(redirect.get_header("location"), Some("/orders"));
        assert!(WebResponse::no_content().body().is_empty());
    }

    #[test]
    fn event_stream_carries_the_sse_headers() {
        let response = WebResponse::event_stream(|_| {});
        assert!(response.is_streaming());
        assert_eq!(response.get_media_type(), Some(MediaType::TextEventStream));
        assert_eq!(response.get_header("Cache-Control"), Some("no-cache"));
        assert_eq!(response.get_header("Connection"), Some("keep-alive"));
    }
}
