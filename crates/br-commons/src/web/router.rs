//! O roteador (`br.commons.web.router.Router`): registro explícito, índice por verbo e cabeçalho `Allow`.

use super::route::{Route, Segment, matches};
use crate::locale::{ErrorKey, Errors};
use crate::protocol::http::Method;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, PoisonError, RwLock};

/// Política de registro injetada no [`Router`] (por exemplo, "só `/api`").
pub type RouteRule = Box<dyn Fn(Method, &str) -> Result<(), String> + Send + Sync>;

/// A rota que casou e os parâmetros do caminho, na ordem do modelo.
pub struct Match {
    /// A rota.
    pub route: Arc<Route>,
    /// Os parâmetros.
    pub path_params: Vec<(String, String)>,
}

struct Allowed {
    segments: Vec<Segment>,
    methods: BTreeSet<Method>,
}

#[derive(Default)]
struct State {
    routes: Vec<Arc<Route>>,
    by_method: BTreeMap<Method, Vec<Arc<Route>>>,
    allowed: BTreeMap<String, Allowed>,
}

/// Registra rotas e acha a que casa: varre só as do verbo, na ordem de registro; a primeira que casa vence.
/// Depois de [`Router::freeze`] todo registro falha e o roteador é só leitura.
#[derive(Default)]
pub struct Router {
    rules: Vec<RouteRule>,
    state: RwLock<State>,
    frozen: AtomicBool,
}

impl Router {
    /// Um roteador sem regras além das do protocolo.
    pub fn new() -> Self {
        Self::default()
    }

    /// Um roteador com regras de registro do cliente.
    pub fn with_rules(rules: Vec<RouteRule>) -> Self {
        Self {
            rules,
            ..Self::default()
        }
    }

    /// Registra uma rota que talvez nem tenha sido montada: a falha da montagem passa direto.
    ///
    /// # Errors
    /// A da montagem, ou a de [`Router::register`].
    pub fn register_built(&self, built: Result<Route, String>) -> Result<Arc<Route>, String> {
        self.register(built?)
    }

    /// Registra `route`.
    ///
    /// # Errors
    /// Roteador congelado, `OPTIONS` (o servidor responde sozinho) ou regra do cliente violada.
    pub fn register(&self, route: Route) -> Result<Arc<Route>, String> {
        let method = route.method();
        let template = route.template().to_owned();
        if self.frozen() {
            return Err(Errors::message(
                ErrorKey::RouterFrozen,
                &[method.as_str().into(), template.as_str().into()],
            )
            .value()
            .to_owned());
        }
        if method == Method::Options {
            return Err(Errors::message(
                ErrorKey::OptionsNotRegistrable,
                &[template.as_str().into()],
            )
            .value()
            .to_owned());
        }
        for rule in &self.rules {
            rule(method, &template)?;
        }
        let route = Arc::new(route);
        let mut state = self.state.write().unwrap_or_else(PoisonError::into_inner);
        state.routes.push(Arc::clone(&route));
        state
            .by_method
            .entry(method)
            .or_default()
            .push(Arc::clone(&route));
        let entry = state.allowed.entry(template).or_insert_with(|| Allowed {
            segments: route.segments().to_vec(),
            methods: BTreeSet::from([Method::Options]),
        });
        entry.methods.insert(method);
        Ok(route)
    }

    /// O valor de `Allow` para `path`: a soma dos métodos de todos os modelos que casam; `None` se nenhum casa.
    pub fn allow_header(&self, path: &str) -> Option<String> {
        let state = self.state.read().unwrap_or_else(PoisonError::into_inner);
        let mut union: Option<BTreeSet<Method>> = None;
        for entry in state.allowed.values() {
            if matches(&entry.segments, path).is_some() {
                union
                    .get_or_insert_with(BTreeSet::new)
                    .extend(entry.methods.iter().copied());
            }
        }
        union.map(|methods| {
            methods
                .iter()
                .map(|method| method.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        })
    }

    /// A primeira rota de `method` que casa com `path`.
    pub fn match_route(&self, method: Method, path: &str) -> Option<Match> {
        let state = self.state.read().unwrap_or_else(PoisonError::into_inner);
        state.by_method.get(&method)?.iter().find_map(|route| {
            route.matches(path).map(|path_params| Match {
                route: Arc::clone(route),
                path_params,
            })
        })
    }

    /// Recusa registros daqui em diante.
    pub fn freeze(&self) {
        self.frozen.store(true, Ordering::SeqCst);
    }

    /// Se já foi congelado.
    pub fn frozen(&self) -> bool {
        self.frozen.load(Ordering::SeqCst)
    }

    /// As rotas, na ordem de registro.
    pub fn routes(&self) -> Vec<Arc<Route>> {
        self.state
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .routes
            .clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::http::{MediaType, Response};

    fn build(method: Method, template: &str, authenticated: bool) -> Result<Route, String> {
        Route::of(
            method,
            template,
            method.has_body().then_some(MediaType::ApplicationJson),
            MediaType::ApplicationJson,
            "",
            "",
            authenticated,
            |_| Response::no_content(),
        )
    }

    #[test]
    fn without_rules_every_verb_but_options_registers() {
        let router = Router::new();
        for method in [
            Method::Get,
            Method::Post,
            Method::Put,
            Method::Patch,
            Method::Delete,
        ] {
            assert!(router.register_built(build(method, "/x", true)).is_ok());
        }
        assert!(
            router
                .register_built(build(Method::Options, "/x", true))
                .is_err()
        );
        assert_eq!(router.routes().len(), 5);
    }

    #[test]
    fn client_rule_fails_the_registration_and_failed_builds_pass_through() {
        let router = Router::with_rules(vec![Box::new(|_, template| {
            if template.starts_with("/api") {
                Ok(())
            } else {
                Err("só /api".to_owned())
            }
        })]);
        assert!(
            router
                .register_built(build(Method::Get, "/api/x", true))
                .is_ok()
        );
        assert_eq!(
            router
                .register_built(build(Method::Get, "/x", true))
                .err()
                .as_deref(),
            Some("só /api")
        );
        assert!(
            router
                .register_built(build(Method::Get, "/{a}/{a}", true))
                .is_err()
        );
    }

    #[test]
    fn allow_sums_templates_of_the_same_shape() {
        let router = Router::new();
        router
            .register_built(build(Method::Get, "/x/{id}", true))
            .unwrap();
        router
            .register_built(build(Method::Delete, "/x/{key}", true))
            .unwrap();
        router
            .register_built(build(Method::Post, "/y", true))
            .unwrap();
        assert_eq!(
            router.allow_header("/x/1").as_deref(),
            Some("GET, DELETE, OPTIONS")
        );
        assert_eq!(router.allow_header("/y").as_deref(), Some("POST, OPTIONS"));
        assert_eq!(router.allow_header("/z"), None);
    }

    #[test]
    fn frozen_router_refuses_registration() {
        let router = Router::new();
        router.freeze();
        assert!(router.frozen());
        assert!(
            router
                .register_built(build(Method::Get, "/x", true))
                .is_err()
        );
    }

    #[test]
    fn match_scans_only_the_verb_and_the_first_registered_wins() {
        let router = Router::new();
        let general = router
            .register_built(build(Method::Get, "/x/{id}", true))
            .unwrap();
        router
            .register_built(build(Method::Get, "/x/new", true))
            .unwrap();
        router
            .register_built(build(Method::Post, "/only-post", true))
            .unwrap();
        let found = router.match_route(Method::Get, "/x/new").unwrap();
        assert!(Arc::ptr_eq(&found.route, &general));
        assert_eq!(found.path_params, [("id".to_owned(), "new".to_owned())]);
        assert!(router.match_route(Method::Get, "/only-post").is_none());
        assert!(router.match_route(Method::Post, "/only-post").is_some());
    }

    #[test]
    fn the_route_keeps_the_authentication_flag_it_was_built_with() {
        let router = Router::new();
        router
            .register_built(build(Method::Get, "/open", false))
            .unwrap();
        router
            .register_built(build(Method::Get, "/closed", true))
            .unwrap();
        assert!(
            !router
                .match_route(Method::Get, "/open")
                .unwrap()
                .route
                .authenticated()
        );
        assert!(
            router
                .match_route(Method::Get, "/closed")
                .unwrap()
                .route
                .authenticated()
        );
    }
}
