//! O htmx embutido (`2.0.11.min.js`), servido sem CDN.

use crate::lang::html::node::{Attribute, Node, build};
use crate::locale::Errors;
use crate::protocol::http::{Filter, Method, Request, Response, Status};

/// A versão embutida.
pub const VERSION: &str = "2.0.11";
/// O caminho em que [`HtmxScript`] serve o script.
pub const PATH: &str = "/br/commons/lang/htmx/2.0.11.min.js";

const ETAG: &str = "\"htmx-2.0.11\"";
const CACHE_CONTROL: &str = "public, max-age=31536000, immutable";
static SCRIPT: &[u8] = include_bytes!("2.0.11.min.js");

/// `<script src="/br/commons/lang/htmx/2.0.11.min.js">`, para o `<head>`.
pub fn htmx_script() -> Node {
    build("script", Attribute::trusted("src", Some(PATH.to_owned())))
}

/// O filtro que serve o htmx em [`PATH`], com cache imutável e `ETag`.
#[derive(Debug, Clone, Copy, Default)]
pub struct HtmxScript;

impl HtmxScript {
    /// Os bytes do script embutido.
    pub fn bytes() -> &'static [u8] {
        SCRIPT
    }
}

impl Filter for HtmxScript {
    fn apply(&self, request: &Request, next: &dyn Fn(&Request) -> Response) -> Response {
        if request.method() != Method::Get || request.path() != PATH {
            return next(request);
        }
        if request.header("If-None-Match") == Some(ETAG) {
            return Response::status(Status::NOT_MODIFIED)
                .header("ETag", ETAG)
                .header("Cache-Control", CACHE_CONTROL);
        }
        if SCRIPT.is_empty() {
            crate::error!(
                "{}",
                Errors::message(crate::locale::ErrorKey::HtmxScriptNotFound, &[PATH.into()])
                    .value()
            );
            return Response::status(Status::INTERNAL_SERVER_ERROR);
        }
        Response::with_body(Status::OK, SCRIPT)
            .header("Content-Type", "text/javascript; charset=utf-8")
            .header("ETag", ETAG)
            .header("Cache-Control", CACHE_CONTROL)
            .header("X-Content-Type-Options", "nosniff")
    }
}
