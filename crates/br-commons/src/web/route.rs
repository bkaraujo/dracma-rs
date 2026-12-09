//! Uma rota (`br.commons.web.router.Route`): verbo, modelo de caminho, o que consome e produz, e o handler.

use super::request::WebRequest;
use crate::locale::{ErrorKey, Errors};
use crate::protocol::http::{MediaType, Method, Response};
use std::sync::Arc;

/// O handler de uma rota.
pub type RouteHandler = Arc<dyn Fn(&WebRequest<'_>) -> Response + Send + Sync>;

/// Um segmento do modelo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Segment {
    /// Texto fixo.
    Literal(String),
    /// `{nome}`: casa um segmento qualquer.
    Param(String),
}

/// Uma rota montada pelo cliente e registrada no [`Router`](super::router::Router); é também a fonte do OpenAPI.
#[derive(Clone)]
pub struct Route {
    method: Method,
    template: String,
    segments: Vec<Segment>,
    param_names: Vec<String>,
    consumes: Option<MediaType>,
    produces: MediaType,
    request_type: &'static str,
    response_type: &'static str,
    authenticated: bool,
    handler: RouteHandler,
}

/// Os segmentos não vazios de um caminho.
pub fn split(path: &str) -> impl Iterator<Item = &str> {
    path.split('/').filter(|segment| !segment.is_empty())
}

fn identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric())
}

fn compile(template: &str) -> Result<(Vec<Segment>, Vec<String>), String> {
    let mut segments = Vec::new();
    let mut names: Vec<String> = Vec::new();
    for part in split(template) {
        if part.len() >= 2 && part.starts_with('{') && part.ends_with('}') {
            let name = &part[1..part.len() - 1];
            let message = |key| {
                Errors::message(key, &[name.into(), template.into()])
                    .value()
                    .to_owned()
            };
            if !identifier(name) {
                return Err(message(ErrorKey::InvalidPathParameter));
            }
            if names.iter().any(|existing| existing == name) {
                return Err(message(ErrorKey::RepeatedPathParameter));
            }
            names.push(name.to_owned());
            segments.push(Segment::Param(name.to_owned()));
        } else {
            segments.push(Segment::Literal(part.to_owned()));
        }
    }
    Ok((segments, names))
}

impl Route {
    /// `GET`, sem corpo.
    ///
    /// # Errors
    /// Modelo inválido: parâmetro com nome inválido ou repetido.
    pub fn get(
        template: &str,
        produces: MediaType,
        response_type: &'static str,
        authenticated: bool,
        handler: impl Fn(&WebRequest<'_>) -> Response + Send + Sync + 'static,
    ) -> Result<Self, String> {
        Self::of(
            Method::Get,
            template,
            None,
            produces,
            "",
            response_type,
            authenticated,
            handler,
        )
    }

    /// `POST`.
    ///
    /// # Errors
    /// Modelo inválido.
    #[allow(clippy::too_many_arguments)]
    pub fn post(
        template: &str,
        consumes: MediaType,
        produces: MediaType,
        request_type: &'static str,
        response_type: &'static str,
        authenticated: bool,
        handler: impl Fn(&WebRequest<'_>) -> Response + Send + Sync + 'static,
    ) -> Result<Self, String> {
        Self::of(
            Method::Post,
            template,
            Some(consumes),
            produces,
            request_type,
            response_type,
            authenticated,
            handler,
        )
    }

    /// `PUT`.
    ///
    /// # Errors
    /// Modelo inválido.
    #[allow(clippy::too_many_arguments)]
    pub fn put(
        template: &str,
        consumes: MediaType,
        produces: MediaType,
        request_type: &'static str,
        response_type: &'static str,
        authenticated: bool,
        handler: impl Fn(&WebRequest<'_>) -> Response + Send + Sync + 'static,
    ) -> Result<Self, String> {
        Self::of(
            Method::Put,
            template,
            Some(consumes),
            produces,
            request_type,
            response_type,
            authenticated,
            handler,
        )
    }

    /// `PATCH`.
    ///
    /// # Errors
    /// Modelo inválido.
    #[allow(clippy::too_many_arguments)]
    pub fn patch(
        template: &str,
        consumes: MediaType,
        produces: MediaType,
        request_type: &'static str,
        response_type: &'static str,
        authenticated: bool,
        handler: impl Fn(&WebRequest<'_>) -> Response + Send + Sync + 'static,
    ) -> Result<Self, String> {
        Self::of(
            Method::Patch,
            template,
            Some(consumes),
            produces,
            request_type,
            response_type,
            authenticated,
            handler,
        )
    }

    /// `DELETE`, sem corpo.
    ///
    /// # Errors
    /// Modelo inválido.
    pub fn delete(
        template: &str,
        produces: MediaType,
        response_type: &'static str,
        authenticated: bool,
        handler: impl Fn(&WebRequest<'_>) -> Response + Send + Sync + 'static,
    ) -> Result<Self, String> {
        Self::of(
            Method::Delete,
            template,
            None,
            produces,
            "",
            response_type,
            authenticated,
            handler,
        )
    }

    /// A forma geral. `authenticated` é explícito em toda fábrica: `false` (login, cadastro) é a exceção.
    ///
    /// # Errors
    /// Modelo inválido: `{nome}` que não é identificador, ou repetido.
    #[allow(clippy::too_many_arguments)]
    pub fn of(
        method: Method,
        template: &str,
        consumes: Option<MediaType>,
        produces: MediaType,
        request_type: &'static str,
        response_type: &'static str,
        authenticated: bool,
        handler: impl Fn(&WebRequest<'_>) -> Response + Send + Sync + 'static,
    ) -> Result<Self, String> {
        let (segments, param_names) = compile(template)?;
        Ok(Self {
            method,
            template: template.to_owned(),
            segments,
            param_names,
            consumes,
            produces,
            request_type,
            response_type,
            authenticated,
            handler: Arc::new(handler),
        })
    }

    /// O verbo.
    pub fn method(&self) -> Method {
        self.method
    }

    /// O modelo, como escrito.
    pub fn template(&self) -> &str {
        &self.template
    }

    /// Os segmentos do modelo.
    pub fn segments(&self) -> &[Segment] {
        &self.segments
    }

    /// Os nomes dos parâmetros, na ordem do modelo.
    pub fn param_names(&self) -> &[String] {
        &self.param_names
    }

    /// O que a rota consome; `None` em verbo sem corpo.
    pub fn consumes(&self) -> Option<MediaType> {
        self.consumes
    }

    /// O que a rota produz.
    pub fn produces(&self) -> MediaType {
        self.produces
    }

    /// O nome do tipo do corpo da requisição (para o OpenAPI).
    pub fn request_type(&self) -> &'static str {
        self.request_type
    }

    /// O nome do tipo do corpo da resposta (para o OpenAPI).
    pub fn response_type(&self) -> &'static str {
        self.response_type
    }

    /// Se exige autenticação.
    pub fn authenticated(&self) -> bool {
        self.authenticated
    }

    /// O handler.
    pub fn handler(&self) -> &RouteHandler {
        &self.handler
    }

    /// Os parâmetros de `path` na ordem do modelo, se ele casa.
    pub fn matches(&self, path: &str) -> Option<Vec<(String, String)>> {
        matches(&self.segments, path)
    }
}

/// Casa `path` com `segments`: um segmento por posição; parâmetro casa qualquer segmento não vazio.
pub fn matches(segments: &[Segment], path: &str) -> Option<Vec<(String, String)>> {
    let mut params = Vec::new();
    let mut parts = split(path);
    for segment in segments {
        let part = parts.next()?;
        match segment {
            Segment::Literal(literal) if literal == part => {}
            Segment::Literal(_) => return None,
            Segment::Param(name) => params.push((name.clone(), part.to_owned())),
        }
    }
    parts.next().is_none().then_some(params)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn route(template: &str) -> Result<Route, String> {
        Route::get(template, MediaType::ApplicationJson, "", true, |_| {
            Response::no_content()
        })
    }

    #[test]
    fn template_becomes_segments_with_named_parameters() {
        let route = route("/a/{id}/b/{kind}").unwrap();
        assert_eq!(route.param_names(), ["id", "kind"]);
        assert_eq!(
            route.matches("/a/7/b/x"),
            Some(vec![("id".into(), "7".into()), ("kind".into(), "x".into())])
        );
        assert_eq!(route.matches("/a/7/b"), None);
        assert_eq!(route.matches("/a/7/c/x"), None);
        assert_eq!(route.matches("/a/7/b/x/y"), None);
    }

    #[test]
    fn literals_are_not_patterns_and_slashes_are_normalized() {
        let built = route("//x.y//(z)/").unwrap();
        assert_eq!(built.matches("/x.y/(z)"), Some(vec![]));
        assert_eq!(built.matches("/xzy/(z)"), None);
        assert_eq!(built.segments().len(), 2);
        assert_eq!(route("/").unwrap().matches("/"), Some(vec![]));
    }

    #[test]
    fn a_braced_segment_that_is_not_a_whole_parameter_is_literal() {
        let route = route("/a{id}").unwrap();
        assert!(route.param_names().is_empty());
        assert_eq!(route.matches("/a{id}"), Some(vec![]));
    }

    #[test]
    fn invalid_and_repeated_parameter_names_fail() {
        assert!(route("/a/{order-id}").is_err());
        assert!(route("/a/{1x}").is_err());
        assert!(route("/a/{}").is_err());
        assert!(route("/a/{id}/{id}").is_err());
    }

    #[test]
    fn verbs_keep_what_they_consume() {
        let get = route("/x").unwrap();
        assert_eq!(get.consumes(), None);
        let post = Route::post(
            "/x",
            MediaType::ApplicationJson,
            MediaType::TextPlain,
            "In",
            "Out",
            false,
            |_| Response::no_content(),
        )
        .unwrap();
        assert_eq!(post.consumes(), Some(MediaType::ApplicationJson));
        assert_eq!((post.request_type(), post.response_type()), ("In", "Out"));
        assert!(!post.authenticated());
        assert!(get.authenticated());
    }
}
