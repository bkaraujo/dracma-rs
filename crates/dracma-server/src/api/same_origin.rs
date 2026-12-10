//! Só as páginas desta máquina chegam ao site, que não tem login (`SameOrigin.java`): o `Host` precisa nomear o
//! loopback, para que a página de outro site não o leia por um nome que aponta para cá (DNS rebinding), e uma
//! requisição que muda algo precisa vir do próprio site, para que outro site não a envie em nome do navegador (CSRF).
//! As duas recusas são 403.

use br_commons::protocol::http::{Filter, Method, Request, Response, Status};

/// O filtro.
pub struct SameOrigin;

const LOOPBACK: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];
/// `Sec-Fetch-Site` de uma requisição do próprio site, ou digitada pela pessoa.
const OWN: [&str; 2] = ["same-origin", "none"];

impl Filter for SameOrigin {
    fn apply(&self, request: &Request, next: &dyn Fn(&Request) -> Response) -> Response {
        let Some(host) = request.header("Host") else {
            return forbidden();
        };
        if !LOOPBACK.contains(&hostname(host).as_str()) {
            return forbidden();
        }
        let reads = matches!(request.method(), Method::Get | Method::Options);
        if reads || own(request, host) {
            next(request)
        } else {
            forbidden()
        }
    }
}

/// Enviada pelo próprio site: nem `Sec-Fetch-Site` nem `Origin` dizem o contrário (cliente sem eles passa).
fn own(request: &Request, host: &str) -> bool {
    let site = request.header("Sec-Fetch-Site");
    let origin = request.header("Origin");
    site.is_none_or(|site| OWN.contains(&site.to_lowercase().as_str()))
        && origin
            .is_none_or(|origin| origin.to_lowercase() == format!("http://{}", host.to_lowercase()))
}

/// `host` sem a porta, em minúsculas; IPv6 mantém os colchetes.
fn hostname(host: &str) -> String {
    let lower = host.trim().to_lowercase();
    if lower.starts_with('[') {
        return match lower.find(']') {
            Some(end) => lower[..=end].to_owned(),
            None => lower,
        };
    }
    match lower.find(':') {
        Some(colon) => lower[..colon].to_owned(),
        None => lower,
    }
}

fn forbidden() -> Response {
    Response::status(Status::FORBIDDEN)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hostname_drops_the_port_and_keeps_ipv6_brackets() {
        assert_eq!(hostname("LocalHost:9001"), "localhost");
        assert_eq!(hostname("[::1]:9001"), "[::1]");
        assert_eq!(hostname("127.0.0.1"), "127.0.0.1");
    }
}
