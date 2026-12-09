//! Cliente HTTP/1.1 sobre `std::net` (novo em relação ao Java): uma requisição por conexão, só `http://`.

use super::media::MediaType;
use super::wire::{self, WireError};
use crate::strings;
use std::io::{BufReader, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

/// A resposta lida.
#[derive(Debug, Clone)]
pub struct ClientResponse {
    status: u16,
    reason: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl ClientResponse {
    /// O código.
    pub fn status(&self) -> u16 {
        self.status
    }

    /// A frase do status, como o servidor a enviou.
    pub fn reason(&self) -> &str {
        &self.reason
    }

    /// O primeiro cabeçalho `name`, sem distinção de caixa.
    pub fn header(&self, name: &str) -> Option<&str> {
        wire::header(&self.headers, name)
    }

    /// Todos os valores do cabeçalho `name` (por exemplo, vários `Set-Cookie`).
    pub fn header_values(&self, name: &str) -> Vec<&str> {
        self.headers
            .iter()
            .filter(|(existing, _)| existing.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
            .collect()
    }

    /// Todos os cabeçalhos.
    pub fn headers(&self) -> &[(String, String)] {
        &self.headers
    }

    /// O corpo.
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// O corpo como texto UTF-8 (substituindo o inválido).
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

/// O cliente: uma conexão por requisição, com tempo limite.
#[derive(Debug, Clone)]
pub struct HttpClient {
    timeout: Duration,
    max_response_size: u64,
}

impl Default for HttpClient {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(30),
            max_response_size: 64 * 1024 * 1024,
        }
    }
}

struct Target {
    host: String,
    port: u16,
    path: String,
}

fn parse_url(url: &str) -> Result<Target, String> {
    let rest = url
        .strip_prefix("http://")
        .ok_or_else(|| format!("URL não suportada (só http://): {url}"))?;
    let (authority, path) = match rest.find(['/', '?']) {
        Some(index) if rest.as_bytes()[index] == b'/' => (&rest[..index], rest[index..].to_owned()),
        Some(index) => (&rest[..index], format!("/{}", &rest[index..])),
        None => (rest, "/".to_owned()),
    };
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) => (
            host,
            port.parse::<u16>()
                .map_err(|_| format!("Porta inválida na URL: {url}"))?,
        ),
        None => (authority, 80),
    };
    if host.is_empty() {
        return Err(format!("URL sem host: {url}"));
    }
    Ok(Target {
        host: host.to_owned(),
        port,
        path,
    })
}

impl HttpClient {
    /// Um cliente com tempo limite de 30 s.
    pub fn new() -> Self {
        Self::default()
    }

    /// Troca o tempo limite de conexão, escrita e leitura.
    #[must_use]
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// `GET url`.
    ///
    /// # Errors
    /// URL inválida ou falha de rede.
    pub fn get(&self, url: &str) -> Result<ClientResponse, String> {
        self.send("GET", url, &[], &[])
    }

    /// `POST url` com `body` do tipo `media_type`.
    ///
    /// # Errors
    /// URL inválida ou falha de rede.
    pub fn post(
        &self,
        url: &str,
        media_type: MediaType,
        body: &[u8],
    ) -> Result<ClientResponse, String> {
        self.send(
            "POST",
            url,
            &[("Content-Type", &media_type.content_type())],
            body,
        )
    }

    /// Envia `method url` com os cabeçalhos e o corpo dados e lê a resposta inteira.
    ///
    /// # Errors
    /// URL inválida, falha de rede, resposta malformada ou maior que o limite.
    pub fn send(
        &self,
        method: &str,
        url: &str,
        headers: &[(&str, &str)],
        body: &[u8],
    ) -> Result<ClientResponse, String> {
        let target = parse_url(url)?;
        let fail = |cause: &dyn std::fmt::Display| format!("{url}: {cause}");
        let address = (target.host.as_str(), target.port)
            .to_socket_addrs()
            .map_err(|e| fail(&e))?
            .next()
            .ok_or_else(|| fail(&"host não resolvido"))?;
        let mut stream =
            TcpStream::connect_timeout(&address, self.timeout).map_err(|e| fail(&e))?;
        stream
            .set_read_timeout(Some(self.timeout))
            .map_err(|e| fail(&e))?;
        stream
            .set_write_timeout(Some(self.timeout))
            .map_err(|e| fail(&e))?;
        let _ = stream.set_nodelay(true);

        let mut all: Vec<(String, String)> = vec![
            (
                "Host".to_owned(),
                format!("{}:{}", target.host, target.port),
            ),
            ("User-Agent".to_owned(), "br-commons".to_owned()),
            ("Connection".to_owned(), "close".to_owned()),
        ];
        for (name, value) in headers {
            if name.contains(['\r', '\n', ':']) || value.contains(['\r', '\n']) {
                return Err(fail(&"cabeçalho inválido"));
            }
            all.retain(|(existing, _)| !existing.eq_ignore_ascii_case(name));
            all.push(((*name).to_owned(), (*value).to_owned()));
        }
        if !body.is_empty() || matches!(method, "POST" | "PUT" | "PATCH") {
            all.push(("Content-Length".to_owned(), body.len().to_string()));
        }
        if method.contains(char::is_whitespace) || target.path.contains(char::is_whitespace) {
            return Err(fail(&"requisição inválida"));
        }
        wire::write_head(
            &mut stream,
            &format!("{method} {} HTTP/1.1", target.path),
            &all,
        )
        .map_err(|e| fail(&e))?;
        stream.write_all(body).map_err(|e| fail(&e))?;
        stream.flush().map_err(|e| fail(&e))?;

        let mut reader = BufReader::new(stream);
        let read_error = |error: WireError| match error {
            WireError::TooLarge => fail(&"resposta grande demais"),
            WireError::Malformed => fail(&"resposta malformada"),
            WireError::Io(cause) => fail(&cause),
        };
        let head = loop {
            let head = wire::read_head(&mut reader)
                .map_err(read_error)?
                .ok_or_else(|| fail(&"conexão fechada sem resposta"))?;
            // 100 Continue e afins precedem a resposta final
            if !head
                .start
                .split_whitespace()
                .nth(1)
                .is_some_and(|code| code.starts_with('1'))
            {
                break head;
            }
        };
        let mut parts = head.start.splitn(3, ' ');
        let version = parts.next().unwrap_or_default();
        let status: u16 = parts
            .next()
            .and_then(|code| code.parse().ok())
            .filter(|_| version.starts_with("HTTP/"))
            .ok_or_else(|| fail(&"linha de status inválida"))?;
        let reason = parts.next().unwrap_or_default().to_owned();
        let bodiless = method == "HEAD" || matches!(status, 204 | 304);
        let body = if bodiless {
            Vec::new()
        } else {
            wire::read_body(&mut reader, &head.headers, self.max_response_size, true)
                .map_err(read_error)?
        };
        let headers = head
            .headers
            .into_iter()
            .map(|(name, value)| (strings::lower(name), value))
            .collect();
        Ok(ClientResponse {
            status,
            reason,
            headers,
            body,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls_are_split_into_host_port_and_path() {
        let target = parse_url("http://localhost:8080/a/b?x=1").unwrap();
        assert_eq!(
            (target.host.as_str(), target.port, target.path.as_str()),
            ("localhost", 8080, "/a/b?x=1")
        );
        let target = parse_url("http://example.com").unwrap();
        assert_eq!((target.port, target.path.as_str()), (80, "/"));
        assert_eq!(parse_url("http://h?q=1").unwrap().path, "/?q=1");
        assert!(parse_url("https://h/").is_err());
        assert!(parse_url("http://h:x/").is_err());
        assert!(parse_url("http:///a").is_err());
    }
}
