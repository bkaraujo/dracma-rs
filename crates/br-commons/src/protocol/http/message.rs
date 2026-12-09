//! Mensagens HTTP do servidor (`br.commons.protocol.http.message` e `server.message`).

use super::cookie::Cookie;
use super::media::MediaType;
use super::method::Method;
use super::multipart::Multipart;
use super::status::Status;
use crate::locale::{ErrorKey, Errors};
use crate::strings;
use std::any::Any;
use std::collections::{BTreeMap, HashMap};
use std::io::Write;
use std::sync::{Arc, Mutex, PoisonError};

/// `Content-Type`.
pub const CONTENT_TYPE: &str = "Content-Type";
/// Cabeçalho de correlação enviado pelo cliente e ecoado na resposta.
pub const REQUEST_ID_HEADER: &str = "X-REQUEST-ID";
/// Chave do MDC com o id da requisição gerado pelo servidor.
pub const REQUEST_ID: &str = "requestId";
/// Chave do MDC com o id de correlação do cliente.
pub const CLIENT_REQUEST_ID: &str = "clientRequestId";

/// Uma requisição já lida. Tudo é imutável, salvo os atributos, que passam dados entre filtros e o handler.
pub struct Request {
    request_id: String,
    method: Method,
    target: String,
    path: String,
    parameters: BTreeMap<String, String>,
    headers: BTreeMap<String, String>,
    body: Vec<u8>,
    multipart: Multipart,
    attributes: Mutex<HashMap<String, Arc<dyn Any + Send + Sync>>>,
}

impl Request {
    /// Monta a requisição a partir do alvo cru (`/a/b?x=1`); o caminho perde a barra final, e caminho e consulta
    /// são decodificados (`%XX`; `+` vira espaço na consulta). Cabeçalho repetido (por caixa): o primeiro vence.
    ///
    /// # Errors
    /// Alvo com percent-encoding inválido.
    pub fn new(
        request_id: &str,
        method: Method,
        target: &str,
        headers: Vec<(String, String)>,
        body: Vec<u8>,
        multipart: Multipart,
    ) -> Result<Self, String> {
        let (raw_path, query) = match target.split_once('?') {
            Some((path, query)) => (path, query),
            None => (target, ""),
        };
        let mut path = percent_decode(raw_path, false)?;
        while path.len() > 1 && path.ends_with('/') {
            path.pop();
        }
        if path.is_empty() {
            path.push('/');
        }
        let mut parameters = BTreeMap::new();
        for pair in query.split('&').filter(|pair| !pair.is_empty()) {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            parameters.insert(percent_decode(name, true)?, percent_decode(value, true)?);
        }
        let mut lowered = BTreeMap::new();
        for (name, value) in headers {
            lowered.entry(strings::lower(name)).or_insert(value);
        }
        Ok(Self {
            request_id: request_id.to_owned(),
            method,
            target: target.to_owned(),
            path,
            parameters,
            headers: lowered,
            body,
            multipart,
            attributes: Mutex::default(),
        })
    }

    /// O id da requisição: sempre do servidor, nunca do cliente.
    pub fn request_id(&self) -> &str {
        &self.request_id
    }

    /// O id de correlação do cliente (`X-REQUEST-ID`), se casa `[A-Za-z0-9._-]{1,64}`; senão `None`.
    pub fn client_request_id(&self) -> Option<String> {
        client_request_id(self.header(REQUEST_ID_HEADER))
    }

    /// O verbo.
    pub fn method(&self) -> Method {
        self.method
    }

    /// O alvo como o navegador o enviou (caminho e consulta crus).
    pub fn target(&self) -> &str {
        &self.target
    }

    /// O caminho decodificado, sem barra final.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// A consulta decodificada; nome repetido: o último.
    pub fn parameters(&self) -> &BTreeMap<String, String> {
        &self.parameters
    }

    /// O cabeçalho `name`, sem distinção de caixa.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(&strings::lower(name)).map(String::as_str)
    }

    /// Todos os cabeçalhos, com nomes em minúsculas.
    pub fn headers(&self) -> &BTreeMap<String, String> {
        &self.headers
    }

    /// O tipo do `Content-Type`.
    pub fn media_type(&self) -> Option<MediaType> {
        MediaType::from_content_type(self.header(CONTENT_TYPE))
    }

    /// O corpo (vazio em multipart).
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// Se há corpo.
    pub fn has_body(&self) -> bool {
        !self.body.is_empty()
    }

    /// Os campos e arquivos de um corpo multipart.
    pub fn multipart(&self) -> &Multipart {
        &self.multipart
    }

    /// O valor do cookie `name` do cabeçalho `Cookie`.
    pub fn cookie(&self, name: &str) -> Option<String> {
        self.header("Cookie")?
            .split(';')
            .filter_map(|pair| pair.trim().split_once('='))
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.to_owned())
    }

    /// Guarda um atributo para quem vem depois na cadeia.
    pub fn set_attribute<T: Any + Send + Sync>(&self, name: &str, value: T) {
        self.attributes
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(name.to_owned(), Arc::new(value));
    }

    /// O atributo `name`, se existe e é do tipo `T`.
    pub fn attribute<T: Any + Send + Sync>(&self, name: &str) -> Option<Arc<T>> {
        let value = self
            .attributes
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(name)
            .cloned()?;
        value.downcast::<T>().ok()
    }
}

/// O id de correlação validado: `[A-Za-z0-9._-]{1,64}`, ou `None`.
pub fn client_request_id(header: Option<&str>) -> Option<String> {
    let value = header?;
    let valid = !value.is_empty()
        && value.len() <= 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'));
    valid.then(|| value.to_owned())
}

/// Decodifica `%XX` (e `+` como espaço quando `plus`); UTF-8 inválido ou `%` truncado é erro.
///
/// # Errors
/// Percent-encoding inválido.
pub fn percent_decode(text: &str, plus: bool) -> Result<String, String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'%' => {
                let digits = bytes
                    .get(index + 1..index + 3)
                    .and_then(|pair| std::str::from_utf8(pair).ok())
                    .and_then(|pair| u8::from_str_radix(pair, 16).ok());
                let Some(byte) = digits else {
                    return Err(malformed(text));
                };
                out.push(byte);
                index += 3;
            }
            b'+' if plus => {
                out.push(b' ');
                index += 1;
            }
            byte => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8(out).map_err(|_| malformed(text))
}

fn malformed(text: &str) -> String {
    Errors::message(ErrorKey::MalformedQuery, &[text.into()])
        .value()
        .to_owned()
}

/// Quem escreve o corpo de uma resposta em fluxo.
pub type StreamWriter = Box<dyn FnOnce(&mut dyn Write) + Send>;

enum Body {
    Fixed(Vec<u8>),
    Stream(Option<StreamWriter>),
}

/// Uma resposta: corpo fixo **ou** em fluxo (SSE). Cookies acumulam; cabeçalho repetido substitui.
pub struct Response {
    status: Status,
    headers: Vec<(String, String)>,
    cookies: Vec<Cookie>,
    body: Body,
}

impl Response {
    /// Resposta sem corpo.
    pub fn status(status: Status) -> Self {
        Self::with_body(status, Vec::new())
    }

    /// Resposta com corpo fixo.
    pub fn with_body(status: Status, body: impl Into<Vec<u8>>) -> Self {
        Self {
            status,
            headers: Vec::new(),
            cookies: Vec::new(),
            body: Body::Fixed(body.into()),
        }
    }

    /// `204 No Content`.
    pub fn no_content() -> Self {
        Self::status(Status::NO_CONTENT)
    }

    /// `200 OK` com o corpo escrito por `writer` enquanto a conexão durar.
    pub fn stream(writer: impl FnOnce(&mut dyn Write) + Send + 'static) -> Self {
        Self {
            status: Status::OK,
            headers: Vec::new(),
            cookies: Vec::new(),
            body: Body::Stream(Some(Box::new(writer))),
        }
    }

    /// Define o cabeçalho; CR ou LF no nome ou valor recusam o cabeçalho (com aviso no log).
    #[must_use]
    pub fn header(self, name: &str, value: &str) -> Self {
        match self.try_header(name, value) {
            Ok(response) => response,
            Err((response, error)) => {
                crate::warn!("{error}");
                response
            }
        }
    }

    /// Como [`Response::header`], mas devolve o motivo da recusa (e a resposta intacta).
    ///
    /// # Errors
    /// Nome ou valor com CR ou LF; vem junto a resposta, sem o cabeçalho.
    #[allow(clippy::result_large_err)]
    pub fn try_header(mut self, name: &str, value: &str) -> Result<Self, (Self, String)> {
        if name.is_empty() || [name, value].iter().any(|part| part.contains(['\r', '\n'])) {
            let error = Errors::message(ErrorKey::InvalidHeader, &[name.trim().into()])
                .value()
                .to_owned();
            return Err((self, error));
        }
        match self
            .headers
            .iter_mut()
            .find(|(existing, _)| existing.eq_ignore_ascii_case(name))
        {
            Some(entry) => entry.1 = value.to_owned(),
            None => self.headers.push((name.to_owned(), value.to_owned())),
        }
        Ok(self)
    }

    /// Define `Content-Type` com o charset do tipo.
    #[must_use]
    pub fn media_type(self, media_type: MediaType) -> Self {
        self.header(CONTENT_TYPE, &media_type.content_type())
    }

    /// Acrescenta um `Set-Cookie`.
    #[must_use]
    pub fn cookie(mut self, cookie: Cookie) -> Self {
        self.cookies.push(cookie);
        self
    }

    /// Troca o status.
    #[must_use]
    pub fn with_status(mut self, status: Status) -> Self {
        self.status = status;
        self
    }

    /// O status.
    pub fn get_status(&self) -> &Status {
        &self.status
    }

    /// Os cabeçalhos, na ordem em que entraram.
    pub fn headers(&self) -> &[(String, String)] {
        &self.headers
    }

    /// O cabeçalho `name`, sem distinção de caixa.
    pub fn get_header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(existing, _)| existing.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    /// Os cookies.
    pub fn cookies(&self) -> &[Cookie] {
        &self.cookies
    }

    /// O tipo do `Content-Type` da resposta.
    pub fn get_media_type(&self) -> Option<MediaType> {
        MediaType::from_content_type(self.get_header(CONTENT_TYPE))
    }

    /// O corpo fixo (vazio se for em fluxo).
    pub fn body(&self) -> &[u8] {
        match &self.body {
            Body::Fixed(bytes) => bytes,
            Body::Stream(_) => &[],
        }
    }

    /// Se há corpo fixo.
    pub fn has_body(&self) -> bool {
        !self.body().is_empty()
    }

    /// Se o corpo é em fluxo.
    pub fn is_streaming(&self) -> bool {
        matches!(self.body, Body::Stream(_))
    }

    /// Retira o escritor do fluxo; só existe uma vez.
    ///
    /// # Errors
    /// O corpo é fixo (ou o escritor já foi retirado).
    pub fn take_stream(&mut self) -> Result<StreamWriter, String> {
        match &mut self.body {
            Body::Stream(writer) => writer.take().ok_or_else(|| {
                Errors::message(ErrorKey::NotStreaming, &[])
                    .value()
                    .to_owned()
            }),
            Body::Fixed(_) => Err(Errors::message(ErrorKey::NotStreaming, &[])
                .value()
                .to_owned()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(target: &str, headers: &[(&str, &str)]) -> Request {
        let headers = headers
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect();
        Request::new(
            "id",
            Method::Get,
            target,
            headers,
            Vec::new(),
            Multipart::default(),
        )
        .unwrap()
    }

    #[test]
    fn constructor_reads_path_and_parameters_from_the_target() {
        let request = request("/a/b/?q=um+dois&q=tres&x=%C3%A9", &[]);
        assert_eq!(request.path(), "/a/b");
        assert_eq!(request.parameters()["q"], "tres");
        assert_eq!(request.parameters()["x"], "é");
        assert_eq!(request.target(), "/a/b/?q=um+dois&q=tres&x=%C3%A9");
        assert_eq!(self::request("/", &[]).path(), "/");
        assert!(
            Request::new(
                "i",
                Method::Get,
                "/?a=%zz",
                vec![],
                vec![],
                Multipart::default()
            )
            .is_err()
        );
    }

    #[test]
    fn headers_are_case_insensitive_and_cookies_are_read() {
        let request = request(
            "/",
            &[
                ("Content-Type", "text/plain"),
                ("Cookie", "A=1; SESSION=xyz"),
            ],
        );
        assert_eq!(request.header("CONTENT-type"), Some("text/plain"));
        assert_eq!(request.media_type(), Some(MediaType::TextPlain));
        assert_eq!(request.cookie("SESSION").as_deref(), Some("xyz"));
        assert_eq!(request.cookie("B"), None);
        assert_eq!(self::request("/", &[]).cookie("A"), None);
    }

    #[test]
    fn client_request_id_is_validated_not_trusted() {
        assert_eq!(
            request("/", &[("X-Request-Id", "abc-1.2_3")])
                .client_request_id()
                .as_deref(),
            Some("abc-1.2_3")
        );
        assert_eq!(
            request("/", &[("X-Request-Id", "a b")]).client_request_id(),
            None
        );
        assert_eq!(
            request("/", &[("X-Request-Id", &"x".repeat(65))]).client_request_id(),
            None
        );
        assert_eq!(request("/", &[]).client_request_id(), None);
    }

    #[test]
    fn attributes_pass_data_down_the_chain() {
        let request = request("/", &[]);
        request.set_attribute("user", "ana".to_owned());
        assert_eq!(
            request
                .attribute::<String>("user")
                .as_deref()
                .map(String::as_str),
            Some("ana")
        );
        assert!(request.attribute::<i32>("user").is_none());
    }

    #[test]
    fn response_headers_replace_and_refuse_line_breaks() {
        let response = Response::status(Status::OK)
            .header("X-A", "1")
            .header("x-a", "2")
            .header("X-B", "a\r\nInjected: 1")
            .media_type(MediaType::TextPlain);
        assert_eq!(response.get_header("X-A"), Some("2"));
        assert_eq!(response.get_header("X-B"), None);
        assert_eq!(response.get_media_type(), Some(MediaType::TextPlain));
        assert!(Response::status(Status::OK).try_header("A\n", "x").is_err());
    }

    #[test]
    fn only_streaming_responses_have_a_writer() {
        assert!(Response::status(Status::OK).take_stream().is_err());
        let mut streaming = Response::stream(|out| {
            let _ = out.write_all(b"x");
        });
        assert!(streaming.is_streaming());
        assert!(streaming.take_stream().is_ok());
    }
}
