//! Arquivos estáticos (`br.commons.web.filter.StaticFiles`).
//!
//! No lugar do classpath do Java, os recursos embutidos entram por [`StaticFiles::embed`] (tipicamente com
//! `include_bytes!`). Só `GET` sob o prefixo; `..` ou `\` no nome: 404. O diretório (desenvolvimento) vence os
//! embutidos; diretório/entrada de diretório: 404. `ETag` em toda resposta, `If-None-Match` igual: 304. Sem `Range`;
//! o 200 leva o arquivo inteiro em memória. `max_age` zero: `no-cache`. Tipo desconhecido: `octet-stream`.
//! `@import` de CSS é resolvido e embutido numa única resposta.

use crate::crypto;
use crate::protocol::http::{Filter, Method, Request, Response, Status};
use crate::strings;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, UNIX_EPOCH};

#[derive(Clone)]
enum Content {
    Bytes(Vec<u8>),
    File(PathBuf),
}

#[derive(Clone)]
struct Entry {
    etag: String,
    content: Content,
}

impl Entry {
    fn bytes(&self) -> std::io::Result<Vec<u8>> {
        match &self.content {
            Content::Bytes(bytes) => Ok(bytes.clone()),
            Content::File(path) => fs::read(path),
        }
    }
}

/// O filtro.
pub struct StaticFiles {
    prefix: String,
    embedded: HashMap<String, &'static [u8]>,
    directory: Option<PathBuf>,
    cache_control: String,
    cache: Mutex<HashMap<String, Entry>>,
}

impl StaticFiles {
    /// Serve sob `prefix`; `directory` (opcional) vence os recursos embutidos.
    pub fn new(prefix: &str, directory: Option<&Path>, max_age: Duration) -> Self {
        Self {
            prefix: if prefix.ends_with('/') {
                prefix.to_owned()
            } else {
                format!("{prefix}/")
            },
            embedded: HashMap::new(),
            directory: directory.map(Path::to_path_buf),
            cache_control: if max_age.is_zero() {
                "no-cache".to_owned()
            } else {
                format!("public, max-age={}", max_age.as_secs())
            },
            cache: Mutex::default(),
        }
    }

    /// Embute o recurso `name` (caminho relativo ao prefixo).
    #[must_use]
    pub fn embed(mut self, name: &str, bytes: &'static [u8]) -> Self {
        self.embedded.insert(name.to_owned(), bytes);
        self
    }

    fn safe(name: &str) -> bool {
        !name.is_empty() && !name.contains("..") && !name.contains('\\')
    }

    fn etag_of(bytes: &[u8]) -> String {
        format!("\"{}\"", crypto::hex(&crypto::sha256(bytes)[..16]))
    }

    fn file_in_directory(&self, name: &str) -> Option<PathBuf> {
        let file = self.directory.as_ref()?.join(name);
        file.exists().then_some(file)
    }

    /// `Ok(None)` = não existe (404).
    fn find(&self, name: &str) -> std::io::Result<Option<Entry>> {
        if name.ends_with(".css") {
            return self.stylesheet(name);
        }
        if let Some(file) = self.file_in_directory(name) {
            if !file.is_file() {
                return Ok(None);
            }
            let meta = fs::metadata(&file)?;
            let modified = meta
                .modified()
                .ok()
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |elapsed| elapsed.as_millis());
            return Ok(Some(Entry {
                etag: format!("\"{:x}-{:x}\"", meta.len(), modified),
                content: Content::File(file),
            }));
        }
        let mut cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(entry) = cache.get(name) {
            return Ok(Some(entry.clone()));
        }
        let Some(bytes) = self.embedded.get(name) else {
            return Ok(None);
        };
        let entry = Entry {
            etag: Self::etag_of(bytes),
            content: Content::Bytes(bytes.to_vec()),
        };
        cache.insert(name.to_owned(), entry.clone());
        Ok(Some(entry))
    }

    fn stylesheet(&self, name: &str) -> std::io::Result<Option<Entry>> {
        if let Some(entry) = self
            .cache
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(name)
        {
            return Ok(Some(entry.clone()));
        }
        let Some(source) = self.source(name)? else {
            return Ok(None);
        };
        let mut chain = HashSet::from([name.to_owned()]);
        let css = self.inline(name, &String::from_utf8_lossy(&source), &mut chain)?;
        let bytes = css.into_bytes();
        let entry = Entry {
            etag: Self::etag_of(&bytes),
            content: Content::Bytes(bytes),
        };
        if self.directory.is_none() {
            self.cache
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(name.to_owned(), entry.clone());
        }
        Ok(Some(entry))
    }

    fn source(&self, name: &str) -> std::io::Result<Option<Vec<u8>>> {
        if let Some(file) = self.file_in_directory(name) {
            return if file.is_file() {
                fs::read(file).map(Some)
            } else {
                Ok(None)
            };
        }
        Ok(self.embedded.get(name).map(|bytes| bytes.to_vec()))
    }

    /// Troca cada `@import "x.css";` que dá para resolver pelo conteúdo do arquivo (recursivamente).
    fn inline(
        &self,
        name: &str,
        css: &str,
        chain: &mut HashSet<String>,
    ) -> std::io::Result<String> {
        let mut result = String::with_capacity(css.len());
        let mut rest = css;
        while let Some(start) = rest.find("@import") {
            result.push_str(&rest[..start]);
            let after = &rest[start..];
            let Some((length, path)) = parse_import(after) else {
                result.push_str("@import");
                rest = &after["@import".len()..];
                continue;
            };
            let replacement = match resolve(name, &path) {
                Some(target) if !chain.contains(&target) => match self.source(&target)? {
                    Some(source) => {
                        chain.insert(target.clone());
                        let inlined =
                            self.inline(&target, &String::from_utf8_lossy(&source), chain)?;
                        chain.remove(&target);
                        inlined
                    }
                    None => after[..length].to_owned(),
                },
                _ => after[..length].to_owned(),
            };
            result.push_str(&replacement);
            rest = &after[length..];
        }
        result.push_str(rest);
        Ok(result)
    }
}

/// `@import url("x");` / `@import "x";` no começo de `text`: o tamanho do trecho e o caminho.
fn parse_import(text: &str) -> Option<(usize, String)> {
    let mut rest = text.strip_prefix("@import")?;
    let whitespace = rest.len() - rest.trim_start().len();
    if whitespace == 0 {
        return None;
    }
    rest = rest.trim_start();
    let mut url = false;
    if let Some(after) = rest.strip_prefix("url(") {
        url = true;
        rest = after.trim_start();
    }
    let quote = rest.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let body = &rest[1..];
    let end = body.find(quote)?;
    let path = body[..end].to_owned();
    rest = body[end + 1..].trim_start();
    if url {
        rest = rest.strip_prefix(')')?.trim_start();
    }
    rest = rest.strip_prefix(';')?;
    Some((text.len() - rest.len(), path))
}

/// O caminho de `path` (relativo a `name`) normalizado; `None` se sai da raiz, é absoluto ou inseguro.
fn resolve(name: &str, path: &str) -> Option<String> {
    if path.contains(':') || path.starts_with("//") {
        return None;
    }
    let mut parts: Vec<&str> = if path.starts_with('/') {
        Vec::new()
    } else {
        let mut base: Vec<&str> = name.split('/').collect();
        base.pop();
        base
    };
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other),
        }
    }
    let target = parts.join("/");
    StaticFiles::safe(&target).then_some(target)
}

fn content_type(name: &str) -> &'static str {
    let extension = name
        .rsplit_once('.')
        .map_or(String::new(), |(_, ext)| strings::lower(ext));
    match extension.as_str() {
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "webmanifest" => "application/manifest+json",
        "html" => "text/html; charset=utf-8",
        "txt" => "text/plain; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}

impl Filter for StaticFiles {
    fn apply(&self, request: &Request, next: &dyn Fn(&Request) -> Response) -> Response {
        if request.method() != Method::Get || !request.path().starts_with(&self.prefix) {
            return next(request);
        }
        let name = &request.path()[self.prefix.len()..];
        if !Self::safe(name) {
            return Response::status(Status::NOT_FOUND);
        }
        let entry = match self.find(name) {
            Ok(Some(entry)) => entry,
            Ok(None) => return Response::status(Status::NOT_FOUND),
            Err(error) => {
                crate::error!("Could not read static file {name}: {error}");
                return Response::status(Status::INTERNAL_SERVER_ERROR);
            }
        };
        if request.header("If-None-Match") == Some(entry.etag.as_str()) {
            return Response::status(Status::NOT_MODIFIED)
                .header("ETag", &entry.etag)
                .header("Cache-Control", &self.cache_control);
        }
        match entry.bytes() {
            Ok(bytes) => Response::with_body(Status::OK, bytes)
                .header("Content-Type", content_type(name))
                .header("ETag", &entry.etag)
                .header("Cache-Control", &self.cache_control)
                .header("X-Content-Type-Options", "nosniff"),
            Err(error) => {
                crate::error!("Could not read static file {name}: {error}");
                Response::status(Status::INTERNAL_SERVER_ERROR)
            }
        }
    }
}
