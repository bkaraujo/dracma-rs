//! O servidor web de ponta a ponta, em portas efêmeras.

use super::filter::{RequestLoggingFilter, StaticFiles};
use super::*;
use crate::json_record;
use crate::protocol::http::{HttpClient, MediaType, Request, Response, Status};
use crate::strings;
use std::fs;
use std::sync::Arc;
use std::time::Duration;

struct Order {
    id: i32,
    name: String,
}
json_record!(Order { id, name });

struct Orders;

impl WebResource for Orders {
    fn routes(&self) -> Vec<Result<Route, String>> {
        vec![
            Route::get(
                "/api/orders/{id}",
                MediaType::ApplicationJson,
                "Order",
                true,
                |request| match request.path_param("id") {
                    Ok(id) => WebResponse::ok(&Order {
                        id: id.parse().unwrap_or(0),
                        name: "pedido".to_owned(),
                    }),
                    Err(_) => WebResponse::problem(&ProblemDetail::of(Status::NOT_FOUND)),
                },
            ),
            Route::post(
                "/api/orders",
                MediaType::ApplicationJson,
                MediaType::ApplicationJson,
                "Order",
                "Order",
                true,
                |request| match request.body_json::<Order>() {
                    Ok(order) => WebResponse::created(&order),
                    Err(error) => WebResponse::problem(&ProblemDetail::with_detail(
                        Status::BAD_REQUEST,
                        error,
                    )),
                },
            ),
            Route::get("/page", MediaType::TextHtml, "", false, |_| {
                Response::with_body(Status::OK, "<p>ok</p>").media_type(MediaType::TextPlain)
            }),
            Route::get("/empty", MediaType::ApplicationJson, "", false, |_| {
                Response::status(Status::OK)
            }),
            Route::get("/error", MediaType::ApplicationJson, "", false, |_| {
                WebResponse::problem(&ProblemDetail::of(Status::CONFLICT))
            }),
            Route::get("/boom", MediaType::ApplicationJson, "", false, |_| {
                panic!("explodiu")
            }),
            // montagem inválida: logada, sem derrubar as outras
            Route::get(
                "/bad/{id}/{id}",
                MediaType::ApplicationJson,
                "",
                false,
                |_| Response::no_content(),
            ),
        ]
    }
}

fn started(configure: impl FnOnce(WebServerBuilder) -> WebServerBuilder) -> WebServer {
    let server = configure(WebServer::builder(0)).build();
    server.register(&[&Orders]);
    server.start().unwrap();
    server
}

fn url(server: &WebServer, path: &str) -> String {
    format!("http://127.0.0.1:{}{path}", server.port())
}

#[test]
fn a_server_on_the_loopback_answers_there_and_stops() {
    let server = started(|b| b.address(std::net::Ipv4Addr::LOCALHOST.into()));
    let found = HttpClient::new()
        .get(&url(&server, "/api/orders/3"))
        .unwrap();
    assert_eq!(found.status(), 200);
    let port = server.port();
    server.stop();
    assert!(std::net::TcpStream::connect(("127.0.0.1", port)).is_err());
}

#[test]
fn registered_resource_answers_over_real_http_and_failing_routes_do_not_stop_the_rest() {
    let server = started(|b| b);
    assert_eq!(server.router().routes().len(), 6);
    let client = HttpClient::new();
    let found = client.get(&url(&server, "/api/orders/7")).unwrap();
    assert_eq!(found.status(), 200);
    assert_eq!(
        found.header("content-type"),
        Some("application/json; charset=utf-8")
    );
    assert_eq!(found.text(), r#"{"id":7,"name":"pedido"}"#);
    let created = client
        .post(
            &url(&server, "/api/orders"),
            MediaType::ApplicationJson,
            br#"{"id":1,"name":"a"}"#,
        )
        .unwrap();
    assert_eq!(created.status(), 201);
    let invalid = client
        .post(
            &url(&server, "/api/orders"),
            MediaType::ApplicationJson,
            b"{",
        )
        .unwrap();
    assert_eq!(invalid.status(), 400);
    server.stop();
}

#[test]
fn registration_after_the_start_is_refused_without_throwing() {
    let server = started(|b| b);
    assert!(server.router().frozen());
    let late = Route::get("/late", MediaType::TextPlain, "", false, |_| {
        Response::no_content()
    });
    assert!(server.router().register_built(late).is_err());
    assert_eq!(
        HttpClient::new()
            .get(&url(&server, "/late"))
            .unwrap()
            .status(),
        404
    );
    server.stop();
}

#[test]
fn success_body_takes_the_registered_produces_and_errors_keep_their_own() {
    let server = started(|b| b);
    let client = HttpClient::new();
    let page = client.get(&url(&server, "/page")).unwrap();
    assert_eq!(
        page.header("content-type"),
        Some("text/html; charset=utf-8")
    );
    let error = client.get(&url(&server, "/error")).unwrap();
    assert_eq!(error.status(), 409);
    assert_eq!(
        error.header("content-type"),
        Some("application/json; charset=utf-8")
    );
    let empty = client.get(&url(&server, "/empty")).unwrap();
    assert_eq!(empty.header("content-type"), None);
    server.stop();
}

#[test]
fn options_answers_allow_before_filters_that_would_reject() {
    let reject =
        |_: &Request, _: &dyn Fn(&Request) -> Response| Response::status(Status::UNAUTHORIZED);
    let server = started(|b| b.filter(reject));
    let client = HttpClient::new();
    let options = client
        .send("OPTIONS", &url(&server, "/api/orders"), &[], &[])
        .unwrap();
    assert_eq!(options.status(), 204);
    assert_eq!(options.header("allow"), Some("POST, OPTIONS"));
    assert_eq!(
        client
            .send("OPTIONS", &url(&server, "/nada"), &[], &[])
            .unwrap()
            .status(),
        404
    );
    assert_eq!(client.get(&url(&server, "/page")).unwrap().status(), 401);
    server.stop();
}

#[test]
fn method_not_allowed_carries_the_same_allow_and_unknown_paths_are_404_problems() {
    let server = started(|b| b);
    let client = HttpClient::new();
    let wrong = client
        .send("DELETE", &url(&server, "/api/orders/1"), &[], &[])
        .unwrap();
    assert_eq!(wrong.status(), 405);
    assert_eq!(wrong.header("allow"), Some("GET, OPTIONS"));
    assert!(wrong.text().contains("\"status\":405"));
    let missing = client.get(&url(&server, "/nao-existe")).unwrap();
    assert_eq!(missing.status(), 404);
    assert!(missing.text().contains("\"title\":\"Not Found\""));
    server.stop();
}

#[test]
fn failure_outside_the_route_answers_problem_detail() {
    let server = started(|b| b);
    let boom = HttpClient::new().get(&url(&server, "/boom")).unwrap();
    assert_eq!(boom.status(), 500);
    assert!(boom.text().contains("\"title\":\"Internal Server Error\""));
    assert!(!boom.text().contains("explodiu"));
    server.stop();
}

fn html() -> [(&'static str, &'static str); 1] {
    [("Accept", "text/html,application/xhtml+xml")]
}

#[test]
fn browser_gets_the_default_404_page_and_api_client_keeps_the_problem_detail() {
    let server = WebServer::new(0);
    server.default_error_pages().unwrap();
    server.start().unwrap();
    let client = HttpClient::new();
    let page = client
        .send("GET", &url(&server, "/x"), &html(), &[])
        .unwrap();
    assert_eq!(page.status(), 404);
    assert_eq!(
        page.header("content-type"),
        Some("text/html; charset=utf-8")
    );
    assert!(page.text().contains("<h1>404</h1>"));
    let api = client
        .send(
            "GET",
            &url(&server, "/x"),
            &[("Accept", "application/json")],
            &[],
        )
        .unwrap();
    assert!(api.text().contains("\"title\":\"Not Found\""));
    server.stop();
}

#[test]
fn exception_becomes_the_500_page_any_status_can_have_a_page_and_headers_are_kept() {
    let server = WebServer::builder(0).build();
    server.register(&[&Orders]);
    server.default_error_pages().unwrap();
    server
        .error_page(
            &Status::CONFLICT,
            Arc::new(|_, status| format!("conflito {}", status.code())),
        )
        .unwrap();
    server
        .error_page(
            &Status::METHOD_NOT_ALLOWED,
            Arc::new(|_, _| "metodo".to_owned()),
        )
        .unwrap();
    server.start().unwrap();
    let client = HttpClient::new();
    let boom = client
        .send("GET", &url(&server, "/boom"), &html(), &[])
        .unwrap();
    assert_eq!(boom.status(), 500);
    assert!(boom.text().contains("<h1>500</h1>"));
    assert_eq!(
        client
            .send("GET", &url(&server, "/error"), &html(), &[])
            .unwrap()
            .text(),
        "conflito 409"
    );
    let wrong = client
        .send("DELETE", &url(&server, "/api/orders/1"), &html(), &[])
        .unwrap();
    assert_eq!((wrong.status(), wrong.text().as_str()), (405, "metodo"));
    assert_eq!(wrong.header("allow"), Some("GET, OPTIONS"));
    // página que já é HTML não é trocada
    assert_eq!(
        client
            .send("GET", &url(&server, "/page"), &html(), &[])
            .unwrap()
            .text(),
        "<p>ok</p>"
    );
    server.stop();
}

#[test]
fn file_page_replaces_the_default_missing_file_fails_and_registration_after_start_fails() {
    let dir = std::env::temp_dir().join(format!("br-web-pages-{}", strings::uuid()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("404.html"), "<h1>meu 404</h1>").unwrap();
    let server = WebServer::new(0);
    server.default_error_pages().unwrap();
    server
        .error_page_file(&Status::NOT_FOUND, &dir.join("404.html"))
        .unwrap();
    assert!(
        server
            .error_page_file(&Status::NOT_FOUND, &dir.join("nao-existe.html"))
            .is_err()
    );
    server.start().unwrap();
    assert!(server.default_error_pages().is_err());
    let page = HttpClient::new()
        .send("GET", &url(&server, "/x"), &html(), &[])
        .unwrap();
    assert_eq!(page.text(), "<h1>meu 404</h1>");
    server.stop();
    let _ = fs::remove_dir_all(&dir);
}

static CSS_BASE: &[u8] = b"@import url(\"theme/colors.css\");\nbody{margin:0}";
static CSS_COLORS: &[u8] = b"a{color:red}";

#[test]
fn static_files_serve_embedded_with_type_cache_etag_and_inline_imports() {
    let files = StaticFiles::new("/static/", None, Duration::from_secs(60))
        .embed("app.js", b"let x=1;")
        .embed("base.css", CSS_BASE)
        .embed("theme/colors.css", CSS_COLORS)
        .embed("broken.css", b"@import \"nope.css\";x{}");
    let server = started(|b| b.filter(files).filter(RequestLoggingFilter::default()));
    let client = HttpClient::new();
    let js = client.get(&url(&server, "/static/app.js")).unwrap();
    assert_eq!(js.text(), "let x=1;");
    assert_eq!(
        js.header("content-type"),
        Some("text/javascript; charset=utf-8")
    );
    assert_eq!(js.header("cache-control"), Some("public, max-age=60"));
    assert_eq!(js.header("x-content-type-options"), Some("nosniff"));
    let etag = js.header("etag").unwrap().to_owned();
    let cached = client
        .send(
            "GET",
            &url(&server, "/static/app.js"),
            &[("If-None-Match", &etag)],
            &[],
        )
        .unwrap();
    assert_eq!(cached.status(), 304);
    let css = client.get(&url(&server, "/static/base.css")).unwrap();
    assert_eq!(css.text(), "a{color:red}\nbody{margin:0}");
    assert_eq!(
        client
            .get(&url(&server, "/static/broken.css"))
            .unwrap()
            .text(),
        "@import \"nope.css\";x{}"
    );
    assert_eq!(
        client
            .get(&url(&server, "/static/nada.js"))
            .unwrap()
            .status(),
        404
    );
    assert_eq!(
        client
            .get(&url(&server, "/static/%2e%2e/secret"))
            .unwrap()
            .status(),
        404
    );
    // fora do prefixo segue a cadeia
    assert_eq!(client.get(&url(&server, "/page")).unwrap().status(), 200);
    server.stop();
}

#[test]
fn static_directory_wins_over_embedded_and_directories_are_not_served() {
    let dir = std::env::temp_dir().join(format!("br-web-static-{}", strings::uuid()));
    fs::create_dir_all(dir.join("sub")).unwrap();
    fs::write(dir.join("app.js"), "from disk").unwrap();
    fs::write(dir.join("a.css"), "@import \"b.css\";a{}").unwrap();
    fs::write(dir.join("b.css"), "b{}").unwrap();
    let files = StaticFiles::new("/s", Some(&dir), Duration::ZERO).embed("app.js", b"embedded");
    let server = started(|b| b.filter(files));
    let client = HttpClient::new();
    let js = client.get(&url(&server, "/s/app.js")).unwrap();
    assert_eq!(js.text(), "from disk");
    assert_eq!(js.header("cache-control"), Some("no-cache"));
    assert_eq!(client.get(&url(&server, "/s/sub")).unwrap().status(), 404);
    assert_eq!(
        client.get(&url(&server, "/s/a.css")).unwrap().text(),
        "b{}a{}"
    );
    // etag muda quando o arquivo importado muda
    let before = client
        .get(&url(&server, "/s/a.css"))
        .unwrap()
        .header("etag")
        .unwrap()
        .to_owned();
    fs::write(dir.join("b.css"), "b{color:blue}").unwrap();
    let after = client
        .get(&url(&server, "/s/a.css"))
        .unwrap()
        .header("etag")
        .unwrap()
        .to_owned();
    assert_ne!(before, after);
    server.stop();
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn lifecycle_starts_and_stops_the_server() {
    use crate::module::Lifecycle;
    let mut server = WebServer::new(0);
    server.initialize().unwrap();
    assert_ne!(server.port(), 0);
    let port = server.port();
    assert_eq!(
        HttpClient::new()
            .get(&format!("http://127.0.0.1:{port}/"))
            .unwrap()
            .status(),
        404
    );
    server.terminate().unwrap();
    assert!(
        HttpClient::new()
            .timeout(Duration::from_millis(500))
            .get(&format!("http://127.0.0.1:{port}/"))
            .is_err()
    );
}
