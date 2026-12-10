//! O servidor HTTP (`br.commons.protocol.http.server`): cadeia de filtros, limites e despacho por conexão.

use super::message::{
    CLIENT_REQUEST_ID, REQUEST_ID, REQUEST_ID_HEADER, Request, Response, client_request_id,
};
use super::method::Method;
use super::multipart::{self, Limits, Multipart, MultipartError};
use super::status::Status;
use super::wire::{self, ChunkedWriter, WireError};
use crate::locale::{ErrorKey, Errors};
use crate::logger::mdc;
use crate::{debug, error, info, strings, warn};
use std::collections::HashMap;
use std::io::{BufReader, BufWriter, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// O fim da cadeia.
pub type Handler = Arc<dyn Fn(&Request) -> Response + Send + Sync>;

/// Um elo da cadeia: decide se chama `next`, e pode alterar a resposta.
pub trait Filter: Send + Sync {
    /// Atende `request`; `next` segue a cadeia.
    fn apply(&self, request: &Request, next: &dyn Fn(&Request) -> Response) -> Response;
}

impl<F> Filter for F
where
    F: Fn(&Request, &dyn Fn(&Request) -> Response) -> Response + Send + Sync,
{
    fn apply(&self, request: &Request, next: &dyn Fn(&Request) -> Response) -> Response {
        self(request, next)
    }
}

/// Quem executa o atendimento de cada conexão (o padrão cria uma thread por conexão).
pub trait Executor: Send + Sync {
    /// Executa `job`, agora ou depois, em qualquer thread.
    fn execute(&self, job: Box<dyn FnOnce() + Send>);
}

/// Uma thread nova por conexão.
pub struct ThreadPerTask;

impl Executor for ThreadPerTask {
    fn execute(&self, job: Box<dyn FnOnce() + Send>) {
        let _ = thread::Builder::new()
            .name("http-connection".to_owned())
            .spawn(job);
    }
}

/// Limite padrão do corpo: 1 MiB.
pub const DEFAULT_MAX_BODY_SIZE: u64 = 1024 * 1024;
/// Variável de ambiente que troca o limite padrão do corpo (bytes).
pub const MAX_BODY_SIZE_VARIABLE: &str = "BR_COMMONS_HTTP_MAX_BODY_SIZE";

/// O limite padrão: [`MAX_BODY_SIZE_VARIABLE`] se for um inteiro positivo; senão (com aviso) 1 MiB.
pub fn default_max_body_size() -> u64 {
    parse_max_body_size(std::env::var(MAX_BODY_SIZE_VARIABLE).ok().as_deref())
}

fn parse_max_body_size(configured: Option<&str>) -> u64 {
    let Some(configured) = configured else {
        return DEFAULT_MAX_BODY_SIZE;
    };
    match configured.trim().parse::<u64>() {
        Ok(size) if size > 0 => size,
        _ => {
            warn!(
                "Invalid {MAX_BODY_SIZE_VARIABLE}: {configured} — using {DEFAULT_MAX_BODY_SIZE} bytes"
            );
            DEFAULT_MAX_BODY_SIZE
        }
    }
}

const READ_TIMEOUT: Duration = Duration::from_secs(30);

type OnFailure = Arc<dyn Fn(&str) -> Response + Send + Sync>;

#[derive(Clone)]
struct Core {
    filters: Vec<Arc<dyn Filter>>,
    handler: Handler,
    on_failure: OnFailure,
    max_body_size: u64,
    multipart: Option<Limits>,
}

#[derive(Default)]
struct Flight {
    count: Mutex<usize>,
    idle: Condvar,
    streams: Mutex<HashMap<u64, TcpStream>>,
    next: AtomicU64,
}

struct FlightGuard {
    flight: Arc<Flight>,
    id: u64,
}

impl Flight {
    fn enter(self: &Arc<Self>, stream: &TcpStream) -> FlightGuard {
        *self.count.lock().unwrap_or_else(PoisonError::into_inner) += 1;
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        if let Ok(clone) = stream.try_clone() {
            self.streams
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(id, clone);
        }
        FlightGuard {
            flight: Arc::clone(self),
            id,
        }
    }

    fn wait_idle(&self, grace: Duration) {
        let deadline = Instant::now() + grace;
        let mut count = self.count.lock().unwrap_or_else(PoisonError::into_inner);
        while *count > 0 {
            let now = Instant::now();
            if now >= deadline {
                return;
            }
            count = self
                .idle
                .wait_timeout(count, deadline - now)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }

    fn cut_connections(&self) {
        for stream in self
            .streams
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .values()
        {
            let _ = stream.shutdown(Shutdown::Both);
        }
    }
}

impl Drop for FlightGuard {
    fn drop(&mut self) {
        self.flight
            .streams
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&self.id);
        let mut count = self
            .flight
            .count
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        *count -= 1;
        self.flight.idle.notify_all();
    }
}

struct Running {
    address: SocketAddr,
    stopping: Arc<AtomicBool>,
    accept: JoinHandle<()>,
}

/// O servidor. Filtros executam na ordem da lista; cada um decide chamar `next`. Qualquer pânico vira a resposta de
/// `on_failure`. O `Lifecycle` é do `WebServer`.
pub struct HttpServer {
    address: IpAddr,
    port: u16,
    core: Core,
    executor: Arc<dyn Executor>,
    flight: Arc<Flight>,
    state: Mutex<Option<Running>>,
}

impl HttpServer {
    /// Um servidor na `port` (0 = efêmera; veja [`HttpServer::port`]) com limite de corpo padrão e 500 em falha.
    pub fn new(
        port: u16,
        filters: Vec<Arc<dyn Filter>>,
        handler: impl Fn(&Request) -> Response + Send + Sync + 'static,
    ) -> Self {
        Self {
            address: IpAddr::V4(Ipv4Addr::UNSPECIFIED),
            port,
            core: Core {
                filters,
                handler: Arc::new(handler),
                on_failure: Arc::new(|_| Response::status(Status::INTERNAL_SERVER_ERROR)),
                max_body_size: default_max_body_size(),
                multipart: None,
            },
            executor: Arc::new(ThreadPerTask),
            flight: Arc::default(),
            state: Mutex::new(None),
        }
    }

    /// O endereço em que escuta (padrão `0.0.0.0`, todas as interfaces); `127.0.0.1` restringe à própria máquina.
    #[must_use]
    pub fn address(mut self, address: IpAddr) -> Self {
        self.address = address;
        self
    }

    /// A resposta a um pânico (recebe a mensagem; nunca a envie ao cliente).
    #[must_use]
    pub fn on_failure(
        mut self,
        on_failure: impl Fn(&str) -> Response + Send + Sync + 'static,
    ) -> Self {
        self.core.on_failure = Arc::new(on_failure);
        self
    }

    /// O limite do corpo em memória (acima: 413); `u64::MAX` = sem limite.
    #[must_use]
    pub fn max_body_size(mut self, bytes: u64) -> Self {
        self.core.max_body_size = bytes;
        self
    }

    /// Liga o multipart: arquivos em disco, sob estes limites.
    #[must_use]
    pub fn multipart(mut self, limits: Limits) -> Self {
        self.core.multipart = Some(limits);
        self
    }

    /// Troca quem executa as conexões (por exemplo, um pool de threads).
    #[must_use]
    pub fn executor(mut self, executor: Arc<dyn Executor>) -> Self {
        self.executor = executor;
        self
    }

    /// Sobe o servidor.
    ///
    /// # Errors
    /// Porta ocupada ou sem permissão.
    pub fn start(&self) -> Result<(), String> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if state.is_some() {
            return Ok(());
        }
        let failed = |cause: &dyn std::fmt::Display| {
            Errors::message(
                ErrorKey::HttpServerStartFailed,
                &[self.port.to_string().into(), cause.to_string().into()],
            )
            .value()
            .to_owned()
        };
        let listener = TcpListener::bind((self.address, self.port)).map_err(|e| failed(&e))?;
        let address = listener.local_addr().map_err(|e| failed(&e))?;
        let port = address.port();
        let stopping = Arc::new(AtomicBool::new(false));
        let core = Arc::new(self.core.clone());
        let executor = Arc::clone(&self.executor);
        let flight = Arc::clone(&self.flight);
        let flag = Arc::clone(&stopping);
        let accept = thread::Builder::new()
            .name("http-accept".to_owned())
            .spawn(move || {
                for incoming in listener.incoming() {
                    if flag.load(Ordering::SeqCst) {
                        break;
                    }
                    let Ok(stream) = incoming else { continue };
                    let guard = flight.enter(&stream);
                    let core = Arc::clone(&core);
                    executor.execute(Box::new(move || {
                        handle_connection(&core, stream);
                        drop(guard);
                    }));
                }
            })
            .map_err(|e| failed(&e))?;
        info!("HTTP server listening on http://localhost:{port}");
        *state = Some(Running {
            address,
            stopping,
            accept,
        });
        Ok(())
    }

    /// Para sem esperar.
    pub fn stop(&self) {
        self.stop_with(Duration::ZERO);
    }

    /// Para de aceitar e espera até `grace` pelas requisições em andamento; as que sobram são cortadas.
    pub fn stop_with(&self, grace: Duration) {
        let running = self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let Some(running) = running else { return };
        running.stopping.store(true, Ordering::SeqCst);
        // acorda o accept bloqueado (escutando em todas as interfaces, pela própria máquina)
        let mut wake = running.address;
        if wake.ip().is_unspecified() {
            wake.set_ip(IpAddr::V4(Ipv4Addr::LOCALHOST));
        }
        let _ = TcpStream::connect_timeout(&wake, Duration::from_secs(2));
        let _ = running.accept.join();
        self.flight.wait_idle(grace);
        self.flight.cut_connections();
    }

    /// A porta real (útil com 0); antes do `start`, a configurada.
    pub fn port(&self) -> u16 {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .map_or(self.port, |running| running.address.port())
    }

    /// Passa `request` pela cadeia sem rede (o que o servidor faz depois de ler a conexão); pânico vira `on_failure`.
    pub fn serve(&self, request: &Request) -> Response {
        run(&self.core, request)
    }
}

fn chain(core: &Core, index: usize, request: &Request) -> Response {
    match core.filters.get(index) {
        None => (core.handler)(request),
        Some(filter) => filter.apply(request, &|next| chain(core, index + 1, next)),
    }
}

fn run(core: &Core, request: &Request) -> Response {
    match catch_unwind(AssertUnwindSafe(|| chain(core, 0, request))) {
        Ok(response) => response,
        Err(payload) => {
            let message = panic_message(payload.as_ref());
            error!("Fatal error dispatching {}: {message}", request.path());
            (core.on_failure)(&message)
        }
    }
}

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|text| (*text).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "panic".to_owned())
}

struct Correlation {
    client: bool,
}

impl Correlation {
    fn push(request_id: &str, client_id: Option<&str>) -> Self {
        mdc::push(REQUEST_ID, request_id);
        if let Some(client_id) = client_id {
            mdc::push(CLIENT_REQUEST_ID, client_id);
        }
        Self {
            client: client_id.is_some(),
        }
    }
}

impl Drop for Correlation {
    fn drop(&mut self) {
        mdc::pop(REQUEST_ID);
        if self.client {
            mdc::pop(CLIENT_REQUEST_ID);
        }
    }
}

fn handle_connection(core: &Core, stream: TcpStream) {
    let _ = stream.set_read_timeout(Some(READ_TIMEOUT));
    let _ = stream.set_write_timeout(Some(READ_TIMEOUT));
    let _ = stream.set_nodelay(true);
    let Ok(read_half) = stream.try_clone() else {
        return;
    };
    let mut connection = Connection {
        reader: BufReader::new(read_half),
        stream,
    };
    connection.serve(core);
}

struct Connection {
    reader: BufReader<TcpStream>,
    stream: TcpStream,
}

impl Connection {
    fn serve(&mut self, core: &Core) {
        let head = match wire::read_head(&mut self.reader) {
            Ok(Some(head)) => head,
            Ok(None) | Err(WireError::Io(_)) => return,
            Err(WireError::TooLarge) => {
                self.reject(Status::REQUEST_HEADER_FIELDS_TOO_LARGE, "", false);
                return;
            }
            Err(WireError::Malformed) => {
                self.reject(Status::BAD_REQUEST, "", false);
                return;
            }
        };
        let mut parts = head.start.split_whitespace();
        let (Some(method), Some(target), Some(version), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            self.reject(Status::BAD_REQUEST, "", false);
            return;
        };
        if !version.starts_with("HTTP/1.") {
            self.reject(Status::HTTP_VERSION_NOT_SUPPORTED, "", false);
            return;
        }
        let request_id = strings::uuid();
        let client_id = client_request_id(head.header(REQUEST_ID_HEADER));
        let _correlation = Correlation::push(&request_id, client_id.as_deref());
        let echoed = client_id.clone().unwrap_or_else(|| request_id.clone());

        let Some(method) = Method::parse(method) else {
            self.reject(Status::METHOD_NOT_ALLOWED, &echoed, true);
            return;
        };
        debug!("[IN ] {version} {method} {target}");

        let content_type = head.header("Content-Type").map(str::to_owned);
        let multipart_limits = core
            .multipart
            .as_ref()
            .filter(|_| multipart::accepts(content_type.as_deref()));
        let limit = multipart_limits.map_or(core.max_body_size, |limits| limits.max_request_size);

        if head
            .header("Expect")
            .is_some_and(|value| value.eq_ignore_ascii_case("100-continue"))
        {
            let declared = head
                .header("Content-Length")
                .and_then(|value| value.trim().parse::<u64>().ok());
            if declared.is_none_or(|length| length <= limit) {
                let _ = self.stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n");
            }
        }

        let body = match wire::read_body(&mut self.reader, &head.headers, limit, false) {
            Ok(body) => body,
            Err(WireError::TooLarge) => {
                debug!("[IN ] CONTENT_TOO_LARGE");
                self.reject(Status::CONTENT_TOO_LARGE, &echoed, true);
                return;
            }
            Err(WireError::Malformed) => {
                self.reject(Status::BAD_REQUEST, &echoed, true);
                return;
            }
            Err(WireError::Io(_)) => return,
        };

        let (body, upload) = match (multipart_limits, content_type.as_deref()) {
            (Some(limits), Some(content_type)) => {
                match multipart::parse(content_type, &body, limits) {
                    Ok(upload) => (Vec::new(), upload),
                    Err(MultipartError::TooLarge) => {
                        self.reject(Status::CONTENT_TOO_LARGE, &echoed, false);
                        return;
                    }
                    Err(MultipartError::Malformed(reason)) => {
                        debug!("[IN ] malformed multipart: {reason}");
                        self.reject(Status::BAD_REQUEST, &echoed, false);
                        return;
                    }
                    Err(MultipartError::Io(cause)) => {
                        error!("Could not store an upload: {cause}");
                        self.send(Response::status(Status::INTERNAL_SERVER_ERROR), &echoed);
                        return;
                    }
                }
            }
            _ => (body, Multipart::default()),
        };

        let request = match Request::new(&request_id, method, target, head.headers, body, upload) {
            Ok(request) => request,
            Err(reason) => {
                debug!("[IN ] malformed query: {reason}");
                self.reject(Status::BAD_REQUEST, &echoed, false);
                return;
            }
        };
        let response = run(core, &request);
        self.send(response, &echoed);
        if let Err(cause) = request.multipart().delete() {
            warn!("Could not delete an uploaded temporary file: {cause}");
        }
    }

    /// Responde sem passar pela cadeia; com `drain`, lê o resto do corpo para o cliente receber a resposta.
    fn reject(&mut self, status: Status, echoed: &str, drain: bool) {
        self.send(Response::status(status), echoed);
        if drain {
            self.drain();
        }
    }

    fn drain(&mut self) {
        let _ = self.stream.shutdown(Shutdown::Write);
        let _ = self.stream.set_read_timeout(Some(Duration::from_secs(2)));
        let mut sink = [0_u8; 8192];
        let mut total = 0_usize;
        while total < 64 * 1024 * 1024 {
            match self.reader.read(&mut sink) {
                Ok(0) | Err(_) => break,
                Ok(read) => total += read,
            }
        }
    }

    fn send(&mut self, response: Response, echoed: &str) {
        // Falha de escrita: o cliente foi embora, nada a fazer.
        let _ = write_response(&mut self.stream, response, echoed);
    }
}

fn write_response(
    stream: &mut TcpStream,
    mut response: Response,
    echoed: &str,
) -> std::io::Result<()> {
    let status = response.get_status().clone();
    let mut headers: Vec<(String, String)> = response
        .headers()
        .iter()
        .filter(|(name, _)| {
            ![
                "content-length",
                "transfer-encoding",
                "connection",
                "x-request-id",
            ]
            .iter()
            .any(|reserved| name.eq_ignore_ascii_case(reserved))
        })
        .cloned()
        .collect();
    for cookie in response.cookies() {
        headers.push(("Set-Cookie".to_owned(), cookie.header()));
    }
    if !echoed.is_empty() {
        headers.push((REQUEST_ID_HEADER.to_owned(), echoed.to_owned()));
    }
    headers.push(("Connection".to_owned(), "close".to_owned()));
    let start = format!("HTTP/1.1 {} {}", status.code(), status.name());

    if response.is_streaming() {
        headers.push(("Transfer-Encoding".to_owned(), "chunked".to_owned()));
        let mut out = BufWriter::new(&mut *stream);
        wire::write_head(&mut out, &start, &headers)?;
        out.flush()?;
        drop(out);
        let Ok(writer) = response.take_stream() else {
            return Ok(());
        };
        let mut chunked = ChunkedWriter::new(&mut *stream);
        let outcome = catch_unwind(AssertUnwindSafe(|| writer(&mut chunked)));
        if outcome.is_err() {
            error!("Streaming body failed");
        }
        return chunked.finish();
    }

    let bodiless = status.code() < 200 || matches!(status.code(), 204 | 304);
    if !bodiless {
        headers.push((
            "Content-Length".to_owned(),
            response.body().len().to_string(),
        ));
    }
    let mut out = BufWriter::new(&mut *stream);
    wire::write_head(&mut out, &start, &headers)?;
    if !bodiless {
        out.write_all(response.body())?;
    }
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_body_limit_is_one_mebibyte_and_configurable() {
        assert_eq!(parse_max_body_size(None), DEFAULT_MAX_BODY_SIZE);
        assert_eq!(parse_max_body_size(Some(" 2048 ")), 2048);
        assert_eq!(parse_max_body_size(Some("abc")), DEFAULT_MAX_BODY_SIZE);
        assert_eq!(parse_max_body_size(Some("0")), DEFAULT_MAX_BODY_SIZE);
    }
}
