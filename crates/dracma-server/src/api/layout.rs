//! O que o cabeçalho de toda tela escreve (`LayoutApi.java`): `/api/fechamento` lê e grava o fechamento do livro, cuja
//! janela o cadeado abre. O mês da aplicação muda só no navegador.

use super::{GENERAL, JsonBody, Notice};
use crate::l10n::string;
use br_commons::chrono::YearMonth;
use br_commons::json_record;
use br_commons::locale::formats::Formats;
use br_commons::locale::l10n::Locale;
use br_commons::protocol::http::Response;
use br_commons::web::{Route, WebRequest, WebResource};
use dracma_accounting::app::LedgerUseCase;

/// Onde a janela abre e envia o fechamento.
pub const PATH: &str = "/fechamento";
/// O campo com o mês (`2026-10`).
const FIELD: &str = "mes";
/// O campo que reabre.
const REOPEN: &str = "reabrir";

/// As rotas do fechamento.
pub struct LayoutApi {
    ledger: LedgerUseCase,
}

impl LayoutApi {
    /// Sobre o caso de uso do livro.
    pub fn new(ledger: LedgerUseCase) -> Self {
        Self { ledger }
    }
}

impl WebResource for LayoutApi {
    fn routes(&self) -> Vec<Result<Route, String>> {
        let reading = self.ledger.clone();
        let writing = self.ledger.clone();
        vec![
            super::get(PATH, move |request| closing(&reading, request)),
            super::post(PATH, move |request| close(&writing, request)),
        ]
    }
}

/// A janela do fechamento: se está fechado, o mês do campo (`2026-10`) e o que isso significa.
struct Closing {
    closed: bool,
    month: String,
    explanation: String,
}
json_record!(Closing {
    closed,
    month,
    explanation
});

/// O cadeado do cabeçalho: o mês fechado (`2026/10`), nenhum quando aberto, e a dica.
struct Lock {
    closed: Option<String>,
    hint: String,
}
json_record!(Lock { closed, hint });

/// O fechamento gravado: o aviso, o cadeado, e a tela de trás lê de novo.
struct Closed {
    notice: Notice,
    lock: Lock,
    reload: bool,
}
json_record!(Closed {
    notice,
    lock,
    reload
});

/// Aberto, o mês do período a fechar; fechado, o mês fechado e o dia em que termina.
fn closing(ledger: &LedgerUseCase, request: &WebRequest<'_>) -> Response {
    let closed = match ledger.closed_period() {
        Ok(closed) => closed,
        Err(error) => return super::failure(&error),
    };
    let month = closed.unwrap_or_else(|| super::period(request));
    let explanation = match closed {
        None => string("forms.ledger.close_explain", &[]),
        Some(closed) => {
            let formats = Formats::new(Locale::current());
            string(
                "forms.ledger.closed_explain",
                &[
                    formats.month_long(closed).as_str().into(),
                    formats.day_month_year(closed.last_day()).as_str().into(),
                ],
            )
        }
    };
    super::ok(&Closing {
        closed: closed.is_some(),
        month: month.to_string(),
        explanation,
    })
}

/// Reabre, ou fecha até o mês enviado; mês inválido é recusado ao lado do campo.
fn close(ledger: &LedgerUseCase, request: &WebRequest<'_>) -> Response {
    let body = JsonBody::of(request);
    if !body.valid() {
        return super::invalid_field(GENERAL, string("forms.common.invalid", &[]));
    }
    if !body.value(REOPEN).is_empty() {
        return closed(ledger, None, string("forms.ledger.reopened", &[]));
    }
    let text = body.value(FIELD);
    let text = text.trim();
    let Some(month) = YearMonth::parse(text) else {
        let key = if text.is_empty() {
            "forms.common.required"
        } else {
            "forms.common.invalid"
        };
        return super::invalid_field(FIELD, string(key, &[]));
    };
    let notice = string("forms.ledger.closed", &[label(month).as_str().into()]);
    closed(ledger, Some(month), notice)
}

fn closed(ledger: &LedgerUseCase, month: Option<YearMonth>, notice: String) -> Response {
    if let Err(error) = ledger.close(month) {
        return super::failure(&error);
    }
    super::ok(&Closed {
        notice: Notice::info(notice),
        lock: lock(month),
        reload: true,
    })
}

fn lock(closed: Option<YearMonth>) -> Lock {
    match closed {
        None => Lock {
            closed: None,
            hint: string("forms.ledger.open_hint", &[]),
        },
        Some(month) => Lock {
            closed: Some(label(month)),
            hint: string("forms.ledger.closed_hint", &[label(month).as_str().into()]),
        },
    }
}

/// O mês fechado como o cadeado mostra: `2026/10`.
fn label(month: YearMonth) -> String {
    format!("{:04}/{:02}", month.year(), month.month())
}

/// `LayoutApiTest.java`: o cabeçalho grava o fechamento do livro pela API; o período muda só no navegador.
#[cfg(test)]
mod tests {
    use crate::testing::{database_or_skip, dracma};
    use br_commons::serializer::Node;
    use br_commons::web::{Browser, Page};

    fn json(page: &Page, status: u16) -> Node {
        assert_eq!(page.code(), status, "{}", page.text());
        br_commons::lang::json::tree(&page.text()).unwrap().unwrap()
    }

    fn text<'a>(node: &'a Node, path: &[&str]) -> Option<&'a str> {
        let mut node = node;
        for key in path {
            node = node.get(key)?;
        }
        match node {
            Node::Text(text) => Some(text),
            _ => None,
        }
    }

    #[test]
    fn there_is_no_route_for_the_period() {
        let app = dracma(database_or_skip!());
        let server = app.server(0);
        let mut browser = Browser::new(&server).header("Host", "localhost");
        assert_eq!(
            browser
                .post_json("/api/periodo", r#"{"mes":"202603"}"#)
                .code(),
            404
        );
    }

    #[test]
    fn open_the_window_closes_up_to_the_month_of_the_period() {
        let app = dracma(database_or_skip!());
        let server = app.server(0);
        let mut browser = Browser::new(&server).header("Host", "localhost");

        let page = browser.send(
            br_commons::protocol::http::Method::Get,
            "/api/fechamento",
            &[("Periodo", "202609")],
            Vec::new(),
        );
        assert_eq!(page.header("Cache-Control"), Some("no-store"));
        let window = json(&page, 200);
        assert_eq!(window.get("closed"), Some(&Node::Bool(false)));
        assert_eq!(text(&window, &["month"]), Some("2026-09"));
        assert_eq!(
            text(&window, &["explanation"]),
            Some(
                "Até o fim do mês escolhido, nenhum lançamento poderá ser incluído, alterado ou excluído."
            )
        );

        let written = json(
            &browser.post_json("/api/fechamento", r#"{"mes":"2026-10"}"#),
            200,
        );
        assert_eq!(
            text(&written, &["notice", "text"]),
            Some("Posição fechada até 2026/10.")
        );
        assert_eq!(text(&written, &["lock", "closed"]), Some("2026/10"));
        assert_eq!(
            text(&written, &["lock", "hint"]),
            Some("Posição fechada até 2026/10. Mudar ou reabrir")
        );
        assert_eq!(written.get("reload"), Some(&Node::Bool(true)));
        assert_eq!(
            app.ledger.closed_period(),
            Ok(br_commons::chrono::YearMonth::new(2026, 10))
        );
    }

    #[test]
    fn closed_the_window_says_up_to_when_and_opens_again() {
        let app = dracma(database_or_skip!());
        app.ledger
            .close(br_commons::chrono::YearMonth::new(2026, 10))
            .unwrap();
        let server = app.server(0);
        let mut browser = Browser::new(&server).header("Host", "localhost");

        let window = json(&browser.get("/api/fechamento"), 200);
        assert_eq!(window.get("closed"), Some(&Node::Bool(true)));
        assert_eq!(text(&window, &["month"]), Some("2026-10"));
        assert_eq!(
            text(&window, &["explanation"]),
            Some(
                "Fechada até outubro de 2026: os lançamentos até 31/10/2026 não podem ser incluídos, alterados nem excluídos."
            )
        );

        let written = json(
            &browser.post_json("/api/fechamento", r#"{"reabrir":"1"}"#),
            200,
        );
        assert_eq!(
            written.get("lock").and_then(|lock| lock.get("closed")),
            Some(&Node::Null)
        );
        assert_eq!(
            text(&written, &["lock", "hint"]),
            Some("Posição aberta. Fechar posição")
        );
        assert_eq!(
            text(&written, &["notice", "text"]),
            Some("Posição reaberta.")
        );
        assert_eq!(app.ledger.closed_period(), Ok(None));
    }

    #[test]
    fn a_month_that_is_not_one_is_refused_beside_its_field() {
        let app = dracma(database_or_skip!());
        let server = app.server(0);
        let mut browser = Browser::new(&server).header("Host", "localhost");

        let blank = json(&browser.post_json("/api/fechamento", r#"{"mes":" "}"#), 422);
        assert_eq!(text(&blank, &["errors", "mes"]), Some("Obrigatório."));
        let wrong = json(
            &browser.post_json("/api/fechamento", r#"{"mes":"10/2026"}"#),
            422,
        );
        assert_eq!(text(&wrong, &["errors", "mes"]), Some("Valor inválido."));
        let nothing = json(&browser.post_json("/api/fechamento", "nada"), 422);
        assert_eq!(text(&nothing, &["errors", ""]), Some("Valor inválido."));
        assert_eq!(app.ledger.closed_period(), Ok(None));
    }

    #[test]
    fn another_host_or_a_write_from_another_site_is_forbidden() {
        let app = dracma(database_or_skip!());
        let server = app.server(0);
        let mut outside = Browser::new(&server).header("Host", "dracma.example");
        assert_eq!(outside.get("/api/fechamento").code(), 403);

        let mut browser = Browser::new(&server).header("Host", "localhost:9001");
        let page = browser.send(
            br_commons::protocol::http::Method::Post,
            "/api/fechamento",
            &[("Origin", "http://evil.example")],
            br#"{"mes":"2026-10"}"#.to_vec(),
        );
        assert_eq!(page.code(), 403);
        assert_eq!(app.ledger.closed_period(), Ok(None));
    }
}
