//! Servidor e cliente de ponta a ponta, em portas efêmeras.

use super::*;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

fn server(
    handler: impl Fn(&Request) -> Response + Send + Sync + 'static,
    configure: impl FnOnce(HttpServer) -> HttpServer,
) -> HttpServer {
    let server = configure(HttpServer::new(0, vec![], handler));
    server.start().unwrap();
    server
}

fn url(server: &HttpServer, path: &str) -> String {
    format!("http://127.0.0.1:{}{path}", server.port())
}

#[test]
fn answers_get_and_post_and_reads_query_cookies_and_headers() {
    let server = server(
        |request| {
            let text = format!(
                "{} {} q={:?} cookie={:?} body={}",
                request.method(),
                request.path(),
                request.parameters().get("q"),
                request.cookie("SID"),
                String::from_utf8_lossy(request.body())
            );
            Response::with_body(Status::CREATED, text).media_type(MediaType::TextPlain)
        },
        |server| server,
    );
    let client = HttpClient::new();
    let get = client
        .send(
            "GET",
            &url(&server, "/a/b/?q=1"),
            &[("Cookie", "SID=xyz")],
            &[],
        )
        .unwrap();
    assert_eq!(get.status(), 201);
    assert_eq!(
        get.header("content-type"),
        Some("text/plain; charset=utf-8")
    );
    assert_eq!(
        get.text(),
        "GET /a/b q=Some(\"1\") cookie=Some(\"xyz\") body="
    );
    let post = client
        .post(&url(&server, "/p"), MediaType::TextPlain, b"ola")
        .unwrap();
    assert!(post.text().ends_with("body=ola"));
    server.stop();
}

#[test]
fn writes_several_set_cookie_headers_and_streams_chunks() {
    let server = server(
        |request| {
            if request.path() == "/stream" {
                return Response::stream(|out| {
                    for part in ["um", "dois", "tres"] {
                        let _ = out.write_all(part.as_bytes());
                        std::thread::sleep(Duration::from_millis(5));
                    }
                })
                .media_type(MediaType::TextEventStream);
            }
            Response::status(Status::OK)
                .cookie(Cookie::session("A", "1").unwrap())
                .cookie(Cookie::session("B", "2").unwrap())
        },
        |server| server,
    );
    let client = HttpClient::new();
    let cookies = client.get(&url(&server, "/")).unwrap();
    assert_eq!(cookies.header_values("set-cookie").len(), 2);
    let stream = client.get(&url(&server, "/stream")).unwrap();
    assert_eq!(stream.header("transfer-encoding"), Some("chunked"));
    assert_eq!(stream.text(), "umdoistres");
    server.stop();
}

#[test]
fn body_up_to_the_limit_passes_and_larger_gets_413() {
    let server = server(
        |request| Response::with_body(Status::OK, request.body().len().to_string()),
        |server| server.max_body_size(10),
    );
    let client = HttpClient::new();
    let exact = client
        .post(&url(&server, "/"), MediaType::TextPlain, &[b'x'; 10])
        .unwrap();
    assert_eq!((exact.status(), exact.text().as_str()), (200, "10"));
    let large = client
        .post(
            &url(&server, "/"),
            MediaType::TextPlain,
            &vec![b'x'; 100_000],
        )
        .unwrap();
    assert_eq!(large.status(), 413);
    server.stop();
}

#[test]
fn malformed_query_gets_400_and_unknown_method_gets_405() {
    let server = server(|_| Response::status(Status::OK), |server| server);
    let client = HttpClient::new();
    assert_eq!(client.get(&url(&server, "/?a=%zz")).unwrap().status(), 400);
    assert_eq!(
        client
            .send("HEAD", &url(&server, "/"), &[], &[])
            .unwrap()
            .status(),
        405
    );
    assert_eq!(
        client
            .send("TRACE", &url(&server, "/"), &[], &[])
            .unwrap()
            .status(),
        405
    );
    server.stop();
}

#[test]
fn response_echoes_the_client_request_id_or_a_generated_one() {
    let server = server(|_| Response::status(Status::OK), |server| server);
    let client = HttpClient::new();
    let echoed = client
        .send(
            "GET",
            &url(&server, "/"),
            &[("X-REQUEST-ID", "abc-123")],
            &[],
        )
        .unwrap();
    assert_eq!(echoed.header("x-request-id"), Some("abc-123"));
    let invalid = client
        .send("GET", &url(&server, "/"), &[("X-REQUEST-ID", "a b!")], &[])
        .unwrap();
    let generated = invalid.header("x-request-id").unwrap();
    assert_ne!(generated, "a b!");
    assert_eq!(generated.len(), 36);
    server.stop();
}

#[test]
fn requests_with_the_same_client_id_get_distinct_sessions() {
    let server = server(
        |request| {
            let session = HttpSession::open(request.request_id());
            let seen = session.attribute::<String>("mark").is_ok();
            session.set_attribute("mark", "x".to_owned());
            Response::with_body(Status::OK, seen.to_string())
        },
        |server| server,
    );
    let client = HttpClient::new();
    for _ in 0..2 {
        let response = client
            .send("GET", &url(&server, "/"), &[("X-REQUEST-ID", "same")], &[])
            .unwrap();
        assert_eq!(response.text(), "false");
    }
    server.stop();
}

#[test]
fn a_panic_becomes_the_failure_response_without_leaking_the_message() {
    let server = server(
        |_| -> Response { panic!("segredo interno") },
        |server| {
            server.on_failure(|_| Response::with_body(Status::INTERNAL_SERVER_ERROR, "falhou"))
        },
    );
    let response = HttpClient::new().get(&url(&server, "/")).unwrap();
    assert_eq!(
        (response.status(), response.text().as_str()),
        (500, "falhou")
    );
    server.stop();
}

#[test]
fn filters_run_in_order_and_may_short_circuit() {
    let log = Arc::new(std::sync::Mutex::new(Vec::new()));
    let first = {
        let log = Arc::clone(&log);
        move |request: &Request, next: &dyn Fn(&Request) -> Response| {
            log.lock().unwrap().push("first");
            next(request)
        }
    };
    let second = {
        let log = Arc::clone(&log);
        move |request: &Request, next: &dyn Fn(&Request) -> Response| {
            log.lock().unwrap().push("second");
            if request.path() == "/denied" {
                return Response::status(Status::FORBIDDEN);
            }
            next(request)
        }
    };
    let server = HttpServer::new(0, vec![Arc::new(first), Arc::new(second)], |_| {
        Response::status(Status::OK)
    });
    server.start().unwrap();
    let client = HttpClient::new();
    assert_eq!(client.get(&url(&server, "/ok")).unwrap().status(), 200);
    assert_eq!(client.get(&url(&server, "/denied")).unwrap().status(), 403);
    assert_eq!(*log.lock().unwrap(), ["first", "second", "first", "second"]);
    server.stop();
}

#[test]
fn streams_an_upload_to_disk_and_deletes_it_afterwards() {
    let dir = std::env::temp_dir().join(format!("br-http-up-{}", crate::strings::uuid()));
    std::fs::create_dir_all(&dir).unwrap();
    let kept = Arc::new(std::sync::Mutex::new(None));
    let seen = Arc::clone(&kept);
    let server = server(
        move |request| {
            let file = &request.multipart().files("f")[0];
            *seen.lock().unwrap() = Some(file.path.clone());
            Response::with_body(
                Status::OK,
                format!(
                    "{}:{}",
                    request.multipart().field("n").unwrap_or(""),
                    file.size
                ),
            )
        },
        |server| {
            server.max_body_size(10).multipart(Limits {
                upload_dir: dir.clone(),
                max_file_size: 1000,
                max_request_size: 100_000,
            })
        },
    );
    let body = "--B\r\nContent-Disposition: form-data; name=\"n\"\r\n\r\nana\r\n--B\r\nContent-Disposition: form-data; name=\"f\"; filename=\"a.bin\"\r\n\r\n0123456789ABCDEF\r\n--B--\r\n";
    let response = HttpClient::new()
        .send(
            "POST",
            &url(&server, "/up"),
            &[("Content-Type", "multipart/form-data; boundary=B")],
            body.as_bytes(),
        )
        .unwrap();
    assert_eq!(response.text(), "ana:16");
    server.stop();
    let path = kept.lock().unwrap().clone().unwrap();
    assert!(!path.exists());
    // corpo malformado: 400
    let server = HttpServer::new(0, vec![], |_| Response::status(Status::OK)).multipart(Limits {
        upload_dir: dir.clone(),
        max_file_size: 10,
        max_request_size: 1000,
    });
    server.start().unwrap();
    let bad = HttpClient::new()
        .send(
            "POST",
            &url(&server, "/"),
            &[("Content-Type", "multipart/form-data; boundary=B")],
            b"lixo",
        )
        .unwrap();
    assert_eq!(bad.status(), 400);
    server.stop();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn sub_second_grace_waits_for_the_request_in_flight() {
    let started = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&started);
    let server = Arc::new(server(
        move |_| {
            flag.store(true, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(300));
            Response::with_body(Status::OK, "feito")
        },
        |server| server,
    ));
    let address = url(&server, "/");
    let client = std::thread::spawn(move || HttpClient::new().get(&address));
    while !started.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_millis(5));
    }
    server.stop_with(Duration::from_millis(500));
    assert_eq!(client.join().unwrap().unwrap().text(), "feito");
}

#[test]
fn speaks_plain_http_to_a_raw_socket() {
    let server = server(|_| Response::with_body(Status::OK, "oi"), |server| server);
    let mut socket = TcpStream::connect(("127.0.0.1", server.port())).unwrap();
    socket
        .write_all(b"GET / HTTP/1.1\r\nHost: x\r\n\r\n")
        .unwrap();
    let mut text = String::new();
    socket.read_to_string(&mut text).unwrap();
    assert!(text.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(text.contains("Content-Length: 2\r\n"));
    assert!(text.ends_with("\r\n\r\noi"));
    // lixo no lugar da linha de requisição
    let mut socket = TcpStream::connect(("127.0.0.1", server.port())).unwrap();
    socket.write_all(b"LIXO\r\n\r\n").unwrap();
    let mut text = String::new();
    socket.read_to_string(&mut text).unwrap();
    assert!(text.starts_with("HTTP/1.1 400"));
    server.stop();
}
