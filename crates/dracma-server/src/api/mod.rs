//! A API JSON (`/api/...`) que as telas leem e escrevem, as mesmas rotas e o mesmo JSON do Java (`Api.java`). Uma leitura
//! devolve os dados de uma tela ou janela; uma escrita devolve o resultado; um formulário recusado, [`invalid`] (422).

mod account;
mod budget;
pub mod entry;
mod import;
mod installments;
mod layout;
pub mod lines;
pub mod money;
mod project;
mod report;
mod rule;
mod same_origin;
mod settings;
mod statement;
pub mod tree;

pub use account::AccountApi;
pub use budget::BudgetApi;
pub use entry::EntryApi;
pub use import::ImportApi;
pub use import::confirm::EntryImportConfirmation;
pub use installments::InstallmentsApi;
pub use layout::LayoutApi;
pub use project::ProjectApi;
pub use report::ReportApi;
pub use rule::RuleApi;
pub use same_origin::SameOrigin;
pub use settings::SettingsApi;
pub use statement::StatementApi;

use br_commons::business::BusinessError;
use br_commons::chrono::YearMonth;
use br_commons::json_record;
use br_commons::protocol::http::{MediaType, Response, Status};
use br_commons::serializer::{Node, ToJson};
use br_commons::web::{Route, WebRequest, WebResponse};
use std::collections::BTreeMap;

/// Onde as rotas da API começam: `/api/contas` são os dados da tela `/contas`.
pub const PREFIX: &str = "/api";

/// A chave dos erros que não são de um campo.
pub const GENERAL: &str = "";

/// O cabeçalho com o mês do navegador (`yyyyMM`), o período da aplicação.
pub const PERIOD_HEADER: &str = "Periodo";

/// Uma rota que devolve dados.
pub fn get(
    path: &str,
    handler: impl Fn(&WebRequest<'_>) -> Response + Send + Sync + 'static,
) -> Result<Route, String> {
    Route::get(
        &format!("{PREFIX}{path}"),
        MediaType::ApplicationJson,
        "Object",
        false,
        handler,
    )
}

/// Uma rota que recebe um objeto JSON ([`JsonBody`]) e devolve o resultado.
pub fn post(
    path: &str,
    handler: impl Fn(&WebRequest<'_>) -> Response + Send + Sync + 'static,
) -> Result<Route, String> {
    Route::post(
        &format!("{PREFIX}{path}"),
        MediaType::ApplicationJson,
        MediaType::ApplicationJson,
        "Object",
        "Object",
        false,
        handler,
    )
}

/// Os dados, nunca guardados pelo navegador.
pub fn ok<T: ToJson + ?Sized>(data: &T) -> Response {
    WebResponse::ok(data).header("Cache-Control", "no-store")
}

/// O formulário recusado: a mensagem de cada campo em erro, [`GENERAL`] para o formulário todo.
pub fn invalid(errors: BTreeMap<String, String>) -> Response {
    WebResponse::json(Status::UNPROCESSABLE_CONTENT, &Refused { errors })
}

/// [`invalid`] de um só campo.
pub fn invalid_field(field: &str, message: String) -> Response {
    invalid(BTreeMap::from([(field.to_owned(), message)]))
}

/// A recusa de uma regra, ao lado do campo a que pertence (`field_of_rule`, pela chave); outra, do formulário todo.
pub fn refused(error: &BusinessError, field_of_rule: &[(&str, &str)]) -> Response {
    if let BusinessError::Infrastructure(_) = error {
        return failure(error);
    }
    let field = field_of_rule
        .iter()
        .find(|(key, _)| *key == error.key())
        .map_or(GENERAL, |(_, field)| field);
    invalid_field(field, error.render_default())
}

/// Uma escrita feita: o aviso e, quando a tela de trás deve ler de novo, o id do que mudou, que ela marca.
pub fn written(notice: Notice, changed: Option<String>) -> Response {
    ok(&Written {
        notice,
        changed,
        reload: true,
    })
}

/// O que se pediu não existe mais: a janela fecha com um aviso de atenção e a tela lê de novo (404).
pub fn gone() -> Response {
    WebResponse::json(
        Status::NOT_FOUND,
        &Written {
            notice: Notice::warning(crate::l10n::string("forms.common.gone", &[])),
            changed: None,
            reload: true,
        },
    )
}

/// O resultado de uma escrita.
pub struct Written {
    /// O aviso.
    pub notice: Notice,
    /// O id do que mudou.
    pub changed: Option<String>,
    /// Se a tela de trás lê de novo.
    pub reload: bool,
}
json_record!(Written {
    notice,
    changed,
    reload
});

/// Uma opção de uma lista: o valor enviado e o rótulo mostrado.
pub struct Choice {
    /// O valor.
    pub value: String,
    /// O rótulo.
    pub label: String,
}
json_record!(Choice { value, label });

/// Falha que não é do formulário (banco fora, por exemplo): logada, 500 sem detalhe.
pub fn failure(error: &BusinessError) -> Response {
    br_commons::error!("{}", error.render_default());
    WebResponse::internal_server_error()
}

/// Um formulário recusado.
pub struct Refused {
    /// A mensagem de cada campo.
    pub errors: BTreeMap<String, String>,
}
json_record!(Refused { errors });

/// Um aviso flutuante: `level` é `info` ou `warning`; `href`, quando há, leva ao resultado, com o nome `link`.
pub struct Notice {
    /// `info` ou `warning`.
    pub level: String,
    /// O texto.
    pub text: String,
    /// O endereço do resultado.
    pub href: Option<String>,
    /// O nome do endereço.
    pub link: Option<String>,
}
json_record!(Notice {
    level,
    text,
    href,
    link
});

impl Notice {
    /// Algo que deu certo.
    pub fn info(text: String) -> Self {
        Self {
            level: "info".to_owned(),
            text,
            href: None,
            link: None,
        }
    }

    /// Algo que pede atenção.
    pub fn warning(text: String) -> Self {
        Self {
            level: "warning".to_owned(),
            ..Self::info(text)
        }
    }
}

/// O objeto JSON que um formulário envia: cada campo pelo nome, um texto ou uma lista de textos. Qualquer outra coisa
/// não é formulário, e [`JsonBody::valid`] é falso.
pub struct JsonBody {
    fields: Option<br_commons::serializer::Map>,
}

impl JsonBody {
    /// O corpo de `request`.
    pub fn of(request: &WebRequest<'_>) -> Self {
        let fields = std::str::from_utf8(request.body())
            .ok()
            .and_then(|text| br_commons::lang::json::tree(text).ok().flatten())
            .and_then(|tree| match tree {
                Node::Map(map) => Some(map),
                _ => None,
            });
        Self { fields }
    }

    /// Se veio um objeto JSON.
    pub fn valid(&self) -> bool {
        self.fields.is_some()
    }

    /// O texto de `name`: o primeiro de uma lista; vazio se não veio.
    pub fn value(&self, name: &str) -> String {
        self.all(name).into_iter().next().unwrap_or_default()
    }

    /// Todos os textos de `name`, na ordem enviada.
    pub fn all(&self, name: &str) -> Vec<String> {
        match self.fields.as_ref().and_then(|fields| fields.get(name)) {
            None | Some(Node::Null) => Vec::new(),
            Some(Node::List(items)) => items.iter().map(text).collect(),
            Some(other) => vec![text(other)],
        }
    }
}

fn text(node: &Node) -> String {
    node.scalar_text().unwrap_or_default()
}

/// O mês da requisição: o do cabeçalho [`PERIOD_HEADER`] (`yyyyMM`), senão o mês corrente.
pub fn period(request: &WebRequest<'_>) -> YearMonth {
    request
        .header(PERIOD_HEADER)
        .and_then(month_token)
        .unwrap_or_else(|| br_commons::chrono::time::today().year_month())
}

/// O mês de `yyyyMM`.
pub fn month_token(token: &str) -> Option<YearMonth> {
    let token = token.trim();
    if token.len() != 6 || !token.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    YearMonth::new(token[0..4].parse().ok()?, token[4..6].parse().ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_is_a_month_of_six_digits() {
        assert_eq!(month_token("202609"), YearMonth::new(2026, 9));
        assert_eq!(month_token("202613"), None);
        assert_eq!(month_token("2026-09"), None);
        assert_eq!(month_token(""), None);
    }

    #[test]
    fn a_notice_carries_its_level_and_null_links() {
        let json = br_commons::lang::json::write(&Notice::info("x".to_owned())).unwrap();
        assert_eq!(
            json,
            r#"{"level":"info","text":"x","href":null,"link":null}"#
        );
    }
}
