//! Um cliente em processo para testes (`Browser`): fala com o [`WebServer`] sem abrir socket, mantém os cookies como
//! um navegador e segue redirecionamentos. O servidor não precisa estar no ar: o `Browser` o congela
//! ([`WebServer::prepare`]) e passa a requisição pela mesma cadeia (filtros, páginas de erro, `OPTIONS`).

use super::server::WebServer;
use crate::protocol::http::{MediaType, Method, Multipart, Request, Response, Status};
use crate::strings;
use std::collections::BTreeMap;

/// A resposta, já lida por inteiro (um fluxo é executado até o fim).
#[derive(Debug, Clone)]
pub struct Page {
    status: Status,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Page {
    /// O status.
    pub fn status(&self) -> &Status {
        &self.status
    }

    /// O código do status.
    pub fn code(&self) -> u16 {
        self.status.code()
    }

    /// O cabeçalho `name`, sem distinção de caixa (um `Set-Cookie` por linha em [`Page::headers`]).
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(existing, _)| existing.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    /// Todos os cabeçalhos, com os `Set-Cookie`.
    pub fn headers(&self) -> &[(String, String)] {
        &self.headers
    }

    /// O corpo.
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// O corpo como texto.
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    /// O tipo do `Content-Type`.
    pub fn media_type(&self) -> Option<MediaType> {
        MediaType::from_content_type(self.header("Content-Type"))
    }
}

/// O cliente em processo.
pub struct Browser<'a> {
    server: &'a WebServer,
    cookies: BTreeMap<String, String>,
    headers: Vec<(String, String)>,
    follow_redirects: bool,
}

const MAX_REDIRECTS: usize = 10;

impl<'a> Browser<'a> {
    /// Um navegador sobre `server`, que manda `Accept: text/html` e segue redirecionamentos.
    pub fn new(server: &'a WebServer) -> Self {
        server.prepare();
        Self {
            server,
            cookies: BTreeMap::new(),
            headers: vec![("Accept".to_owned(), "text/html".to_owned())],
            follow_redirects: true,
        }
    }

    /// Manda `name: value` em toda requisição daqui em diante (troca o anterior de mesmo nome).
    #[must_use]
    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers
            .retain(|(existing, _)| !existing.eq_ignore_ascii_case(name));
        self.headers.push((name.to_owned(), value.to_owned()));
        self
    }

    /// Liga ou desliga o seguimento de `3xx` com `Location`.
    #[must_use]
    pub fn follow_redirects(mut self, follow: bool) -> Self {
        self.follow_redirects = follow;
        self
    }

    /// O valor do cookie `name` guardado.
    pub fn cookie(&self, name: &str) -> Option<&str> {
        self.cookies.get(name).map(String::as_str)
    }

    /// `GET target`.
    pub fn get(&mut self, target: &str) -> Page {
        self.send(Method::Get, target, &[], Vec::new())
    }

    /// `POST target` com um formulário `application/x-www-form-urlencoded`.
    pub fn post_form(&mut self, target: &str, fields: &[(&str, &str)]) -> Page {
        let body = fields
            .iter()
            .map(|(name, value)| format!("{}={}", encode(name), encode(value)))
            .collect::<Vec<_>>()
            .join("&");
        self.send(
            Method::Post,
            target,
            &[("Content-Type", "application/x-www-form-urlencoded")],
            body.into_bytes(),
        )
    }

    /// `POST target` com um corpo JSON.
    pub fn post_json(&mut self, target: &str, json: &str) -> Page {
        self.send(
            Method::Post,
            target,
            &[
                ("Content-Type", "application/json"),
                ("Accept", "application/json"),
            ],
            json.as_bytes().to_vec(),
        )
    }

    /// Envia a requisição; `extra` vence os cabeçalhos padrão.
    pub fn send(
        &mut self,
        method: Method,
        target: &str,
        extra: &[(&str, &str)],
        body: Vec<u8>,
    ) -> Page {
        let mut page = self.once(method, target, extra, body);
        let mut followed = 0;
        while self.follow_redirects && followed < MAX_REDIRECTS && (300..400).contains(&page.code())
        {
            let Some(location) = page.header("Location").map(str::to_owned) else {
                break;
            };
            page = self.once(Method::Get, &location, &[], Vec::new());
            followed += 1;
        }
        page
    }

    fn once(
        &mut self,
        method: Method,
        target: &str,
        extra: &[(&str, &str)],
        body: Vec<u8>,
    ) -> Page {
        let mut headers: Vec<(String, String)> = self
            .headers
            .iter()
            .filter(|(name, _)| {
                !extra
                    .iter()
                    .any(|(other, _)| other.eq_ignore_ascii_case(name))
            })
            .cloned()
            .collect();
        headers.extend(
            extra
                .iter()
                .map(|(name, value)| ((*name).to_owned(), (*value).to_owned())),
        );
        if !self.cookies.is_empty() {
            let jar = self
                .cookies
                .iter()
                .map(|(name, value)| format!("{name}={value}"))
                .collect::<Vec<_>>()
                .join("; ");
            headers.push(("Cookie".to_owned(), jar));
        }
        let request = match Request::new(
            &strings::uuid(),
            method,
            target,
            headers,
            body,
            Multipart::default(),
        ) {
            Ok(request) => request,
            Err(_) => return self.read(Response::status(Status::BAD_REQUEST)),
        };
        let response = self.server.dispatch(&request);
        self.read(response)
    }

    fn read(&mut self, mut response: Response) -> Page {
        for cookie in response.cookies() {
            if cookie.max_age().is_some_and(|age| age.is_zero()) {
                self.cookies.remove(cookie.name());
            } else {
                self.cookies
                    .insert(cookie.name().to_owned(), cookie.value().to_owned());
            }
        }
        let mut headers = response.headers().to_vec();
        headers.extend(
            response
                .cookies()
                .iter()
                .map(|cookie| ("Set-Cookie".to_owned(), cookie.header())),
        );
        let body = if response.is_streaming() {
            let mut buffer = Vec::new();
            if let Ok(writer) = response.take_stream() {
                writer(&mut buffer);
            }
            buffer
        } else {
            response.body().to_vec()
        };
        Page {
            status: response.get_status().clone(),
            headers,
            body,
        }
    }
}

fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(char::from(byte))
            }
            b' ' => out.push('+'),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::http::Cookie;
    use crate::web::{ProblemDetail, Route, WebResource, WebResponse};

    struct Pages;

    impl WebResource for Pages {
        fn routes(&self) -> Vec<Result<Route, String>> {
            vec![
                Route::get("/login", MediaType::TextHtml, "", false, |_| {
                    WebResponse::redirect("/home").cookie(Cookie::session("SID", "abc").unwrap())
                }),
                Route::get(
                    "/home",
                    MediaType::TextHtml,
                    "",
                    true,
                    |request| match request.cookie("SID") {
                        Some(sid) => WebResponse::html(Status::OK, &format!("oi {sid}")),
                        None => WebResponse::problem(&ProblemDetail::of(Status::UNAUTHORIZED)),
                    },
                ),
                Route::get("/logout", MediaType::TextHtml, "", true, |_| {
                    WebResponse::no_content().cookie(Cookie::expired("SID").unwrap())
                }),
                Route::post(
                    "/echo",
                    MediaType::UrlEncoded,
                    MediaType::TextPlain,
                    "Form",
                    "",
                    false,
                    |request| match request.body_form() {
                        Ok(form) => crate::protocol::http::Response::with_body(
                            Status::OK,
                            form.value("q").to_owned(),
                        ),
                        Err(error) => WebResponse::problem(&ProblemDetail::with_detail(
                            Status::BAD_REQUEST,
                            error,
                        )),
                    },
                ),
                Route::get("/sse", MediaType::TextEventStream, "", false, |_| {
                    WebResponse::event_stream(|out| {
                        let _ = out.write_all(b"data: 1\n\n");
                    })
                }),
            ]
        }
    }

    #[test]
    fn keeps_cookies_follows_redirects_and_never_opens_a_socket() {
        let server = WebServer::new(0);
        server.register(&[&Pages]);
        server.default_error_pages().unwrap();
        let mut browser = Browser::new(&server);
        assert_eq!(browser.get("/home").code(), 401);
        let page = browser.get("/login");
        assert_eq!((page.code(), page.text().as_str()), (200, "oi abc"));
        assert_eq!(browser.cookie("SID"), Some("abc"));
        assert_eq!(browser.get("/logout").code(), 204);
        assert_eq!(browser.cookie("SID"), None);
        assert_eq!(server.port(), 0);
    }

    #[test]
    fn can_stop_at_the_redirect_and_posts_forms_and_reads_streams() {
        let server = WebServer::new(0);
        server.register(&[&Pages]);
        let mut manual = Browser::new(&server).follow_redirects(false);
        let redirect = manual.get("/login");
        assert_eq!(
            (redirect.code(), redirect.header("location")),
            (303, Some("/home"))
        );
        assert!(
            redirect
                .headers()
                .iter()
                .any(|(name, value)| name == "Set-Cookie" && value.starts_with("SID=abc"))
        );

        let mut browser = Browser::new(&server);
        assert_eq!(
            browser.post_form("/echo", &[("q", "a b&c é")]).text(),
            "a b&c é"
        );
        let stream = browser.get("/sse");
        assert_eq!(
            (stream.media_type(), stream.text().as_str()),
            (Some(MediaType::TextEventStream), "data: 1\n\n")
        );
    }

    #[test]
    fn error_pages_depend_on_the_accept_header() {
        let server = WebServer::new(0);
        server.default_error_pages().unwrap();
        let html = Browser::new(&server).get("/nada");
        assert!(html.text().contains("<h1>404</h1>"));
        let json = Browser::new(&server)
            .header("Accept", "application/json")
            .get("/nada");
        assert!(json.text().contains("\"title\":\"Not Found\""));
        assert_eq!(json.media_type(), Some(MediaType::ApplicationJson));
    }
}
