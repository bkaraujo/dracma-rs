//! Log de acesso (`br.commons.web.filter.RequestLoggingFilter`): `método caminho -> status`.

use crate::info;
use crate::protocol::http::{Filter, Request, Response};

/// Loga cada requisição (sem a consulta, que pode levar dado). Pula caminhos que **começam** com um prefixo
/// ignorado (padrão `/static/`, `/.well-known/`) ou **terminam** com um sufixo ignorado (padrão `.webmanifest`).
pub struct RequestLoggingFilter {
    ignored_prefixes: Vec<String>,
    ignored_suffixes: Vec<String>,
}

impl Default for RequestLoggingFilter {
    fn default() -> Self {
        Self::new(&["/static/", "/.well-known/"], &[".webmanifest"])
    }
}

impl RequestLoggingFilter {
    /// Com listas próprias de prefixos e sufixos ignorados.
    pub fn new(ignored_prefixes: &[&str], ignored_suffixes: &[&str]) -> Self {
        Self {
            ignored_prefixes: ignored_prefixes.iter().map(|p| (*p).to_owned()).collect(),
            ignored_suffixes: ignored_suffixes.iter().map(|s| (*s).to_owned()).collect(),
        }
    }

    /// Se o caminho não é logado.
    pub fn ignored(&self, path: &str) -> bool {
        self.ignored_prefixes
            .iter()
            .any(|prefix| path.starts_with(prefix.as_str()))
            || self
                .ignored_suffixes
                .iter()
                .any(|suffix| path.ends_with(suffix.as_str()))
    }
}

impl Filter for RequestLoggingFilter {
    fn apply(&self, request: &Request, next: &dyn Fn(&Request) -> Response) -> Response {
        let response = next(request);
        if !self.ignored(request.path()) {
            let raw = request.target().split('?').next().unwrap_or_default();
            let status = response.get_status();
            info!(
                "{} {raw} -> {} {}",
                request.method(),
                status.code(),
                status.name()
            );
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_skip_only_prefixes_and_suffixes() {
        let filter = RequestLoggingFilter::default();
        assert!(filter.ignored("/static/app.css"));
        assert!(filter.ignored("/.well-known/x"));
        assert!(filter.ignored("/site.webmanifest"));
        assert!(!filter.ignored("/api/static/x"));
        assert!(!filter.ignored("/api"));
    }

    #[test]
    fn lists_are_configurable() {
        let filter = RequestLoggingFilter::new(&["/health"], &[]);
        assert!(filter.ignored("/health/live"));
        assert!(!filter.ignored("/static/x"));
        assert!(!filter.ignored("/a.webmanifest"));
    }
}
