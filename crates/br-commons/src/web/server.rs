//! O servidor web (`br.commons.web.server`): `HttpServer` + roteador + páginas de erro + `OPTIONS`.

use super::filter::{ErrorPage, ErrorPages};
use super::pool::ThreadPool;
use super::problem::ProblemDetail;
use super::request::WebRequest;
use super::response::WebResponse;
use super::route::Route;
use super::router::Router;
use crate::business::BusinessError;
use crate::locale::{ErrorKey, Errors};
use crate::module::Lifecycle;
use crate::protocol::http::server::Executor;
use crate::protocol::http::{Filter, HttpServer, Limits, Method, Request, Response, Status};
use crate::{debug, error};
use std::net::IpAddr;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

/// Uma fatia de rotas: cada uma é montada e entregue ao servidor (sem varredura de classes).
pub trait WebResource {
    /// As rotas; uma que falhar na montagem é logada e não impede as outras.
    fn routes(&self) -> Vec<Result<Route, String>>;
}

/// Responde `OPTIONS` com `Allow` antes dos filtros do cliente (preflight não carrega credencial).
pub struct PreflightFilter {
    router: Arc<Router>,
}

impl PreflightFilter {
    /// Um filtro sobre `router`.
    pub fn new(router: Arc<Router>) -> Self {
        Self { router }
    }
}

impl Filter for PreflightFilter {
    fn apply(&self, request: &Request, next: &dyn Fn(&Request) -> Response) -> Response {
        if request.method() != Method::Options {
            return next(request);
        }
        match self.router.allow_header(request.path()) {
            None => not_found(),
            Some(allow) => WebResponse::no_content().header("Allow", &allow),
        }
    }
}

/// O `404` do despachante.
pub fn not_found() -> Response {
    WebResponse::problem(&ProblemDetail::with_detail(
        Status::NOT_FOUND,
        Errors::message(ErrorKey::RouteNotFound, &[]).value(),
    ))
}

fn dispatch(router: &Router, request: &Request) -> Response {
    debug!("Handling {} {}", request.method(), request.path());
    let Some(found) = router.match_route(request.method(), request.path()) else {
        return match router.allow_header(request.path()) {
            None => not_found(),
            Some(allow) => WebResponse::problem(&ProblemDetail::of(Status::METHOD_NOT_ALLOWED))
                .header("Allow", &allow),
        };
    };
    let route = &found.route;
    let web = WebRequest::new(request, route, &found.path_params);
    let response = (route.handler())(&web);
    // Em 2xx com corpo ou fluxo, o tipo é o que a rota declara; o resto passa intacto.
    if response.get_status().is_success() && (response.has_body() || response.is_streaming()) {
        return response.media_type(route.produces());
    }
    response
}

/// Configura um [`WebServer`].
pub struct WebServerBuilder {
    address: Option<IpAddr>,
    port: u16,
    router: Router,
    filters: Vec<Arc<dyn Filter>>,
    max_body_size: Option<u64>,
    multipart: Option<Limits>,
    threads: usize,
}

impl WebServerBuilder {
    /// O roteador (com as regras de registro do cliente).
    #[must_use]
    pub fn router(mut self, router: Router) -> Self {
        self.router = router;
        self
    }

    /// Acrescenta um filtro, depois dos embutidos (`ErrorPages` e `PreflightFilter`).
    #[must_use]
    pub fn filter(mut self, filter: impl Filter + 'static) -> Self {
        self.filters.push(Arc::new(filter));
        self
    }

    /// O limite do corpo em memória.
    #[must_use]
    pub fn max_body_size(mut self, bytes: u64) -> Self {
        self.max_body_size = Some(bytes);
        self
    }

    /// Liga o multipart.
    #[must_use]
    pub fn multipart(mut self, limits: Limits) -> Self {
        self.multipart = Some(limits);
        self
    }

    /// O endereço em que escuta (padrão: todas as interfaces); `127.0.0.1` restringe à própria máquina.
    #[must_use]
    pub fn address(mut self, address: IpAddr) -> Self {
        self.address = Some(address);
        self
    }

    /// O tamanho do pool de threads.
    #[must_use]
    pub fn threads(mut self, threads: usize) -> Self {
        self.threads = threads;
        self
    }

    /// Monta o servidor (ainda parado).
    pub fn build(self) -> WebServer {
        let router = Arc::new(self.router);
        let pages = Arc::new(ErrorPages::new());
        let mut chain: Vec<Arc<dyn Filter>> = vec![
            pages.clone() as Arc<dyn Filter>,
            Arc::new(PreflightFilter::new(Arc::clone(&router))),
        ];
        chain.extend(self.filters);
        let dispatcher = Arc::clone(&router);
        let mut http = HttpServer::new(self.port, chain, move |request| {
            dispatch(&dispatcher, request)
        })
        .on_failure(|_| WebResponse::internal_server_error())
        .executor(Arc::new(ThreadPool::new(self.threads, "web-server")) as Arc<dyn Executor>);
        if let Some(address) = self.address {
            http = http.address(address);
        }
        if let Some(bytes) = self.max_body_size {
            http = http.max_body_size(bytes);
        }
        if let Some(limits) = self.multipart {
            http = http.multipart(limits);
        }
        WebServer {
            router,
            pages,
            http,
        }
    }
}

/// O servidor web: custódia do [`HttpServer`], registro de recursos e páginas de erro. Registre tudo antes do
/// [`WebServer::start`]: ele congela o roteador e as páginas.
pub struct WebServer {
    router: Arc<Router>,
    pages: Arc<ErrorPages>,
    http: HttpServer,
}

impl WebServer {
    /// Um servidor na `port` (0 = efêmera), sem filtros além dos embutidos.
    pub fn new(port: u16) -> Self {
        Self::builder(port).build()
    }

    /// Começa a configurar um servidor.
    pub fn builder(port: u16) -> WebServerBuilder {
        WebServerBuilder {
            address: None,
            port,
            router: Router::new(),
            filters: Vec::new(),
            max_body_size: None,
            multipart: None,
            threads: ThreadPool::default_size(),
        }
    }

    /// O roteador.
    pub fn router(&self) -> &Router {
        &self.router
    }

    /// Registra as rotas dos recursos; falha de montagem ou de registro é logada e não para o servidor nem as
    /// outras rotas.
    pub fn register(&self, resources: &[&dyn WebResource]) {
        for resource in resources {
            for built in resource.routes() {
                if let Err(message) = self.router.register_built(built) {
                    error!("{message}");
                }
            }
        }
    }

    /// A página de `status`, montada por `page`.
    ///
    /// # Errors
    /// Páginas já congeladas (o servidor subiu).
    pub fn error_page(&self, status: &Status, page: ErrorPage) -> Result<(), String> {
        self.pages.register(status, page)
    }

    /// A página de `status`, lida uma vez de `file`.
    ///
    /// # Errors
    /// Arquivo ausente ou ilegível, ou páginas congeladas.
    pub fn error_page_file(&self, status: &Status, file: &Path) -> Result<(), String> {
        self.pages.register_file(status, file)
    }

    /// As páginas embutidas de 404 e 500.
    ///
    /// # Errors
    /// Páginas congeladas.
    pub fn default_error_pages(&self) -> Result<(), String> {
        self.pages.defaults()
    }

    /// Congela roteador e páginas (o que o [`WebServer::start`] faz), para usar o servidor sem rede: veja
    /// [`WebServer::dispatch`] e o `Browser`.
    pub fn prepare(&self) {
        self.router.freeze();
        self.pages.freeze();
    }

    /// Passa `request` pela cadeia sem rede.
    pub fn dispatch(&self, request: &Request) -> Response {
        self.http.serve(request)
    }

    /// Sobe o servidor.
    ///
    /// # Errors
    /// Porta ocupada ou sem permissão.
    pub fn start(&self) -> Result<(), String> {
        self.prepare();
        self.http.start()
    }

    /// Para sem esperar.
    pub fn stop(&self) {
        self.http.stop();
    }

    /// Para esperando até `grace` pelo que está em andamento.
    pub fn stop_with(&self, grace: Duration) {
        self.http.stop_with(grace);
    }

    /// A porta real.
    pub fn port(&self) -> u16 {
        self.http.port()
    }
}

/// `initialize` sobe o servidor; `terminate` o derruba. Quem sobe a aplicação segura o processo vivo.
impl Lifecycle for WebServer {
    fn initialize(&mut self) -> Result<(), BusinessError> {
        self.start().map_err(BusinessError::Infrastructure)
    }

    fn terminate(&mut self) -> Result<(), BusinessError> {
        self.stop();
        Ok(())
    }

    fn name(&self) -> String {
        format!("WebServer:{}", self.port())
    }
}
