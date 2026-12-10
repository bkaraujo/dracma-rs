//! As configurações (`SettingsApi.java`, `SettingsRules.java`): `GET /api/configuracao` dá os tempos guardados, os limites
//! e as propriedades CSS que o cabeçalho leva; `POST` guarda os enviados, e um campo fora de forma volta ao lado dele.
//! Gravado, a tela lê de novo e leva os novos tempos ao cabeçalho.

use super::{JsonBody, Notice};
use crate::l10n::string;
use br_commons::business::BusinessError;
use br_commons::json_record;
use br_commons::lang::html::form::{self, Field, FieldSpec, InputType, ValidationRule};
use br_commons::protocol::http::Response;
use br_commons::web::{Route, WebRequest, WebResource};
use dracma_accounting::app::{MAX_SECONDS, MIN_SECONDS, SettingsUseCase};
use dracma_accounting::domain::Setting;
use std::collections::BTreeMap;

/// A tela das configurações.
pub const PATH: &str = "/configuracao";
/// O campo do tempo do aviso.
const TOAST: &str = "aviso";
/// O campo do tempo de destaque da linha editada.
const HIGHLIGHT: &str = "destaque";
/// Cada campo e a configuração que guarda.
const INPUTS: [(&str, Setting); 2] = [
    (TOAST, Setting::DurationToast),
    (HIGHLIGHT, Setting::DurationHighlight),
];

/// As rotas das configurações.
pub struct SettingsApi {
    settings: SettingsUseCase,
}

impl SettingsApi {
    /// Sobre o caso de uso das configurações.
    pub fn new(settings: SettingsUseCase) -> Self {
        Self { settings }
    }
}

impl WebResource for SettingsApi {
    fn routes(&self) -> Vec<Result<Route, String>> {
        let reading = self.settings.clone();
        let writing = self.settings.clone();
        vec![
            super::get(PATH, move |_| preferences(&reading)),
            super::post(PATH, move |request| save(&writing, request)),
        ]
    }
}

/// Os tempos guardados, por campo; os limites de um tempo; e as propriedades CSS que o cabeçalho leva.
struct Preferences {
    values: BTreeMap<String, String>,
    min: i64,
    max: i64,
    css: String,
}
json_record!(Preferences {
    values,
    min,
    max,
    css
});

/// Uma escrita feita: o aviso, o que mudou (nada aqui) e a tela lê de novo (`Written.java`).
struct Written {
    notice: Notice,
    changed: Option<String>,
    reload: bool,
}
json_record!(Written {
    notice,
    changed,
    reload
});

fn preferences(settings: &SettingsUseCase) -> Response {
    match stored(settings) {
        Ok(values) => {
            let css = css(&values[TOAST], &values[HIGHLIGHT]);
            super::ok(&Preferences {
                values,
                min: MIN_SECONDS,
                max: MAX_SECONDS,
                css,
            })
        }
        Err(error) => super::failure(&error),
    }
}

/// O valor de cada campo, como guardado.
fn stored(settings: &SettingsUseCase) -> Result<BTreeMap<String, String>, BusinessError> {
    INPUTS
        .iter()
        .map(|(field, setting)| Ok(((*field).to_owned(), settings.settings(setting.name())?)))
        .collect()
}

/// As propriedades de `:root` que as folhas de estilo leem (`SettingsStyle.css()`).
pub fn css(toast: &str, highlight: &str) -> String {
    format!(":root {{ --toast-lifetime: {toast}s; --highlight-lifetime: {highlight}s; }}")
}

fn save(settings: &SettingsUseCase, request: &WebRequest<'_>) -> Response {
    // como o Java, um corpo que não é objeto não é recusado à parte: os campos vêm vazios, obrigatórios
    let body = JsonBody::of(request);
    let fields = match fields() {
        Ok(fields) => fields,
        Err(error) => return super::failure(&BusinessError::Infrastructure(error)),
    };
    let errors: BTreeMap<String, String> = form::check_all(&fields, |name| vec![body.value(name)])
        .into_iter()
        .map(|violation| (violation.field, violation_message(violation.rule)))
        .collect();
    if !errors.is_empty() {
        return super::invalid(errors);
    }
    for (field, setting) in INPUTS {
        if let Err(error) = settings.update(setting.name(), &whole_seconds(&body.value(field))) {
            return super::failure(&error);
        }
    }
    super::ok(&Written {
        notice: Notice::info(string("forms.settings.saved", &[])),
        changed: None,
        reload: true,
    })
}

/// Um número de segundos inteiros que o caso de uso aceita.
fn fields() -> Result<Vec<Field>, String> {
    INPUTS
        .iter()
        .map(|(name, _)| {
            FieldSpec::of(name, InputType::Number)
                .as_required()
                .with_min(&MIN_SECONDS.to_string())
                .with_max(&MAX_SECONDS.to_string())
                .with_step("1")
                .build()
        })
        .collect()
}

/// A mensagem de uma regra violada (`Validator.java`).
fn violation_message(rule: ValidationRule) -> String {
    let key = match rule {
        ValidationRule::Required => "forms.common.required",
        ValidationRule::TooLong => "forms.common.too_long",
        _ => "forms.common.invalid",
    };
    string(key, &[])
}

/// Os segundos inteiros de um valor já conferido: `1e1` ou `10.0` vão como `10`.
fn whole_seconds(value: &str) -> String {
    // conferido: um número inteiro de MIN_SECONDS a MAX_SECONDS, exato num f64
    #[expect(
        clippy::cast_possible_truncation,
        reason = "o valor conferido é inteiro e de 1 a 60"
    )]
    let seconds = value.trim().parse::<f64>().unwrap_or_default() as i64;
    seconds.to_string()
}

/// `SettingsApiTest.java`: os tempos guardados, gravados, e um tempo fora de forma recusado ao lado do campo.
#[cfg(test)]
mod tests {
    use super::whole_seconds;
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
    fn whole_seconds_of_a_checked_number() {
        assert_eq!(whole_seconds("1e1"), "10");
        assert_eq!(whole_seconds("10.0"), "10");
        assert_eq!(whole_seconds("7"), "7");
    }

    #[test]
    fn the_stored_times_come_with_their_bounds_and_the_css() {
        let app = dracma(database_or_skip!());
        let server = app.server(0);
        let mut browser = Browser::new(&server).header("Host", "localhost");
        let page = browser.get("/api/configuracao");
        assert_eq!(page.header("Cache-Control"), Some("no-store"));
        assert_eq!(
            page.text(),
            r#"{"values":{"aviso":"3","destaque":"5"},"min":1,"max":60,"css":":root { --toast-lifetime: 3s; --highlight-lifetime: 5s; }"}"#
        );
    }

    #[test]
    fn the_times_saved_come_back_and_reach_the_head() {
        let app = dracma(database_or_skip!());
        let server = app.server(0);
        let mut browser = Browser::new(&server).header("Host", "localhost");

        let saved = json(
            &browser.post_json("/api/configuracao", r#"{"aviso":"7","destaque":"1e1"}"#),
            200,
        );
        assert_eq!(
            text(&saved, &["notice", "text"]),
            Some("Configuração salva.")
        );
        assert_eq!(saved.get("changed"), Some(&Node::Null));
        assert_eq!(saved.get("reload"), Some(&Node::Bool(true)));

        let settings = json(&browser.get("/api/configuracao"), 200);
        assert_eq!(text(&settings, &["values", "aviso"]), Some("7"));
        assert_eq!(text(&settings, &["values", "destaque"]), Some("10"));
        assert!(
            text(&settings, &["css"])
                .unwrap()
                .contains("--toast-lifetime: 7s")
        );
    }

    #[test]
    fn a_time_out_of_shape_is_refused_beside_its_field() {
        let app = dracma(database_or_skip!());
        let server = app.server(0);
        let mut browser = Browser::new(&server).header("Host", "localhost");

        let refused = json(
            &browser.post_json("/api/configuracao", r#"{"aviso":"abc","destaque":"5"}"#),
            422,
        );
        assert_eq!(
            text(&refused, &["errors", "aviso"]),
            Some("Valor inválido.")
        );
        assert_eq!(refused.get("errors").and_then(|e| e.get("destaque")), None);

        for (body, field, message) in [
            (
                r#"{"aviso":"0","destaque":"5"}"#,
                "aviso",
                "Valor inválido.",
            ),
            (
                r#"{"aviso":"3","destaque":"61"}"#,
                "destaque",
                "Valor inválido.",
            ),
            (
                r#"{"aviso":"1.5","destaque":"5"}"#,
                "aviso",
                "Valor inválido.",
            ),
            (r#"{"destaque":"5"}"#, "aviso", "Obrigatório."),
        ] {
            let refused = json(&browser.post_json("/api/configuracao", body), 422);
            assert_eq!(text(&refused, &["errors", field]), Some(message), "{body}");
        }
        let nothing = json(&browser.post_json("/api/configuracao", "nada"), 422);
        assert_eq!(text(&nothing, &["errors", "aviso"]), Some("Obrigatório."));
        assert_eq!(
            text(&nothing, &["errors", "destaque"]),
            Some("Obrigatório.")
        );

        let settings = json(&browser.get("/api/configuracao"), 200);
        assert_eq!(text(&settings, &["values", "aviso"]), Some("3"));
    }
}
