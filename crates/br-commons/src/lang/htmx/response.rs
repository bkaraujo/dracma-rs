//! Os cabeçalhos `HX-*` da resposta (`HtmxResponse`).

use super::swap::{HxSwap, SwapSpec};
use crate::lang::json;
use crate::protocol::http::Response;
use crate::serializer::{Map, Node, ToJson};

type Events = Vec<(String, Option<Node>)>;

/// Embrulha uma resposta e escreve os cabeçalhos do htmx; termine com [`HtmxResponse::into_response`]. Valor com CR
/// ou LF (`push_url`/`location` vindos de dado) é recusado pela resposta (com aviso): valide o dado antes.
pub struct HtmxResponse {
    response: Response,
    events: Vec<(&'static str, Events)>,
}

impl HtmxResponse {
    /// Embrulha `response`.
    pub fn of(response: Response) -> Self {
        Self {
            response,
            events: Vec::new(),
        }
    }

    /// A resposta com os cabeçalhos.
    pub fn into_response(self) -> Response {
        self.response
    }

    fn header(mut self, name: &str, value: &str) -> Self {
        self.response = self.response.header(name, value);
        self
    }

    /// `HX-Location`: navegação AJAX.
    #[must_use]
    pub fn location(self, path: &str) -> Self {
        self.header("HX-Location", path)
    }

    /// `HX-Redirect`: navegação completa.
    #[must_use]
    pub fn redirect(self, url: &str) -> Self {
        self.header("HX-Redirect", url)
    }

    /// `HX-Refresh`.
    #[must_use]
    pub fn refresh(self) -> Self {
        self.header("HX-Refresh", "true")
    }

    /// `HX-Push-Url`.
    #[must_use]
    pub fn push_url(self, url: &str) -> Self {
        self.header("HX-Push-Url", url)
    }

    /// `HX-Push-Url: false`.
    #[must_use]
    pub fn no_push_url(self) -> Self {
        self.header("HX-Push-Url", "false")
    }

    /// `HX-Replace-Url`.
    #[must_use]
    pub fn replace_url(self, url: &str) -> Self {
        self.header("HX-Replace-Url", url)
    }

    /// `HX-Replace-Url: false`.
    #[must_use]
    pub fn no_replace_url(self) -> Self {
        self.header("HX-Replace-Url", "false")
    }

    /// `HX-Reswap` com um estilo.
    #[must_use]
    pub fn reswap(self, style: HxSwap) -> Self {
        self.header("HX-Reswap", style.token())
    }

    /// `HX-Reswap` com modificadores.
    #[must_use]
    pub fn reswap_spec(self, spec: &SwapSpec) -> Self {
        self.header("HX-Reswap", &spec.token())
    }

    /// `HX-Retarget`.
    #[must_use]
    pub fn retarget(self, selector: &str) -> Self {
        self.header("HX-Retarget", selector)
    }

    /// `HX-Reselect`.
    #[must_use]
    pub fn reselect(self, selector: &str) -> Self {
        self.header("HX-Reselect", selector)
    }

    /// `HX-Trigger` só com nomes.
    #[must_use]
    pub fn trigger(self, names: &[&str]) -> Self {
        self.events(
            "HX-Trigger",
            names
                .iter()
                .map(|name| ((*name).to_owned(), None))
                .collect(),
        )
    }

    /// `HX-Trigger` com detalhe por evento.
    #[must_use]
    pub fn trigger_detailed<T: ToJson>(self, events: &[(&str, T)]) -> Self {
        self.events(
            "HX-Trigger",
            events
                .iter()
                .map(|(name, detail)| ((*name).to_owned(), Some(detail.to_json())))
                .collect(),
        )
    }

    /// `HX-Trigger-After-Swap` só com nomes.
    #[must_use]
    pub fn trigger_after_swap(self, names: &[&str]) -> Self {
        self.events(
            "HX-Trigger-After-Swap",
            names
                .iter()
                .map(|name| ((*name).to_owned(), None))
                .collect(),
        )
    }

    /// `HX-Trigger-After-Settle` só com nomes.
    #[must_use]
    pub fn trigger_after_settle(self, names: &[&str]) -> Self {
        self.events(
            "HX-Trigger-After-Settle",
            names
                .iter()
                .map(|name| ((*name).to_owned(), None))
                .collect(),
        )
    }

    /// Acumula eventos por cabeçalho. Só nomes: lista `a, b`; algum com detalhe: JSON (evento sem detalhe vai `""`).
    fn events(mut self, header: &'static str, added: Vec<(String, Option<Node>)>) -> Self {
        let position = self.events.iter().position(|(name, _)| *name == header);
        let slot = match position {
            Some(index) => &mut self.events[index].1,
            None => {
                self.events.push((header, Vec::new()));
                let last = self.events.len() - 1;
                &mut self.events[last].1
            }
        };
        for (name, detail) in added {
            match slot.iter_mut().find(|(existing, _)| *existing == name) {
                Some(entry) => entry.1 = detail,
                None => slot.push((name, detail)),
            }
        }
        let accumulated = slot.clone();
        let value = if accumulated.iter().all(|(_, detail)| detail.is_none()) {
            accumulated
                .iter()
                .map(|(name, _)| name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        } else {
            let mut map = Map::new();
            for (name, detail) in &accumulated {
                map.insert(
                    name,
                    detail.clone().unwrap_or_else(|| Node::Text(String::new())),
                );
            }
            json::write(&Node::Map(map)).unwrap_or_default()
        };
        self.header(header, &value)
    }
}
