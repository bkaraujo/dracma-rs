//! Cliente da API JSON do servidor: leituras, escritas e a tradução dos erros (`ProblemDetail`, recusas 422, "não existe mais")
//! para algo que a tela mostra. Só interpreta o JSON atual do servidor; não o altera.

use br_commons::lang::json;
use br_commons::protocol::http::{HttpClient, MediaType};
use br_commons::serializer::{Map, Node};
use std::collections::HashMap;
use std::fmt;
use std::time::Duration;

/// Falha de uma chamada à API.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiError {
    /// Sem conexão com o servidor (recusada, tempo esgotado, URL inválida).
    Offline(String),
    /// O servidor recusou: status e o `ProblemDetail` (`title`, `detail`).
    Refused {
        /// Código HTTP.
        status: u16,
        /// Nome do status.
        title: String,
        /// Detalhe legível.
        detail: String,
    },
    /// O que se pediu não existe mais (404 com aviso): o texto do aviso.
    Gone(String),
    /// Resposta que não é o JSON esperado.
    Malformed(String),
}

impl ApiError {
    /// Título curto para o aviso da tela.
    pub fn title(&self) -> String {
        match self {
            Self::Offline(_) => "Servidor indisponível".to_owned(),
            Self::Refused { status, title, .. } => format!("{status} {title}"),
            Self::Gone(_) => "Não existe mais".to_owned(),
            Self::Malformed(_) => "Resposta inesperada".to_owned(),
        }
    }

    /// Explicação para o aviso da tela.
    pub fn detail(&self) -> &str {
        match self {
            Self::Offline(cause) | Self::Malformed(cause) | Self::Gone(cause) => cause,
            Self::Refused { detail, .. } => detail,
        }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.title(), self.detail())
    }
}

/// O congelamento (inativação) de uma conta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freeze {
    /// Ativa.
    None,
    /// Inativada por si mesma: pode ser reativada.
    Own,
    /// Inativa porque uma conta acima dela está inativa.
    Inherited,
}

/// Uma conta do plano de contas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// Identificador.
    pub id: String,
    /// Identificador da conta pai (vazio na raiz).
    pub parent: String,
    /// Nível na árvore (0 = raiz).
    pub depth: usize,
    /// Nome.
    pub name: String,
    /// Nome mostrado na árvore.
    pub label: String,
    /// Tem contas abaixo (mostra o recolher/expandir)?
    pub branch: bool,
    /// Nome do tipo (`Ativo`, `Despesa`...).
    pub kind: String,
    /// Inativa (ela mesma ou herdado)?
    pub inactive: bool,
    /// É um grupo (aceita subcontas)?
    pub group: bool,
    /// Pode ser editada, inativada e excluída?
    pub editable: bool,
    /// Congelamento.
    pub freeze: Freeze,
}

/// Uma opção de lista: o valor enviado e o texto mostrado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opt {
    /// Valor enviado.
    pub value: String,
    /// Texto mostrado.
    pub label: String,
}

/// O formulário de uma conta: valores iniciais e as listas de tipo e de conta pai.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Form {
    /// Valores iniciais por campo (`name`, `type`, `parent`).
    pub values: HashMap<String, String>,
    /// Tipos de conta.
    pub types: Vec<Opt>,
    /// Contas que podem ser a pai.
    pub parents: Vec<Opt>,
}

/// A confirmação de uma exclusão: o que vai junto e para onde os lançamentos podem ir.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deletion {
    /// Caminho da conta.
    pub path: String,
    /// Caminhos das subcontas que também saem.
    pub below: Vec<String>,
    /// Quantos lançamentos a conta tem.
    pub transactions: u64,
    /// Contas para onde os lançamentos podem ir.
    pub targets: Vec<Opt>,
}

/// Gravidade de um aviso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// Informação (gravou).
    Info,
    /// Atenção (o item não existe mais...).
    Warning,
    /// Falha da chamada (o servidor não respondeu, resposta inesperada).
    Error,
}

/// O aviso que a API devolve a cada escrita.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// Gravidade.
    pub level: Level,
    /// Texto.
    pub text: String,
}

/// O resultado de uma escrita aceita.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Written {
    /// O aviso a mostrar.
    pub notice: Notice,
    /// O que mudou (a tela destaca), se houver.
    pub changed: Option<String>,
    /// A tela atrás deve ler de novo?
    pub reload: bool,
}

/// Uma escrita que não foi aceita.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteError {
    /// Formulário recusado: a mensagem de cada campo (`""` para o formulário todo).
    Refused(HashMap<String, String>),
    /// Falha da chamada.
    Failed(ApiError),
}

/// A configuração da interface: tempos em segundos e os limites aceitos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// Valores por campo (`aviso`, `destaque`).
    pub values: HashMap<String, String>,
    /// Menor valor aceito.
    pub min: u32,
    /// Maior valor aceito.
    pub max: u32,
}

impl Settings {
    /// Os segundos do campo `name`, ou `fallback` se faltar ou não for número.
    pub fn seconds(&self, name: &str, fallback: u32) -> u32 {
        self.values
            .get(name)
            .and_then(|text| text.trim().parse().ok())
            .unwrap_or(fallback)
    }
}

/// O cliente da API.
#[derive(Debug, Clone)]
pub struct Api {
    base: String,
    client: HttpClient,
}

fn text_of(node: Option<&Node>, key: &str) -> String {
    node.and_then(|node| node.get(key))
        .and_then(Node::scalar_text)
        .unwrap_or_default()
}

fn options_of(node: Option<&Node>, key: &str) -> Vec<Opt> {
    node.and_then(|node| node.get(key))
        .and_then(Node::as_list)
        .unwrap_or_default()
        .iter()
        .map(|option| Opt {
            value: text_of(Some(option), "value"),
            label: text_of(Some(option), "label"),
        })
        .collect()
}

fn written_of(tree: &Node) -> Option<Written> {
    let notice = tree.get("notice")?;
    let level = if text_of(Some(notice), "level") == "warning" {
        Level::Warning
    } else {
        Level::Info
    };
    let changed = text_of(Some(tree), "changed");
    Some(Written {
        notice: Notice {
            level,
            text: text_of(Some(notice), "text"),
        },
        changed: (!changed.is_empty()).then_some(changed),
        reload: text_of(Some(tree), "reload") != "false",
    })
}

impl Api {
    /// Cliente de `base` (URL sem barra final) com tempo limite de 5 s.
    pub fn new(base: &str) -> Self {
        Self {
            base: base.to_owned(),
            client: HttpClient::new().timeout(Duration::from_secs(5)),
        }
    }

    /// `GET /api{path}` como árvore JSON.
    ///
    /// # Errors
    /// [`ApiError`] por falha de rede, recusa do servidor, item que não existe mais ou corpo que não é JSON.
    pub fn get(&self, path: &str) -> Result<Node, ApiError> {
        let response = self
            .client
            .get(&format!("{}/api{path}", self.base))
            .map_err(ApiError::Offline)?;
        let status = response.status();
        let tree = json::tree(&response.text());
        if !(200..300).contains(&status) {
            let problem = tree.ok().flatten();
            if status == 404
                && let Some(written) = problem.as_ref().and_then(written_of)
            {
                return Err(ApiError::Gone(written.notice.text));
            }
            let field = |key: &str| {
                let value = text_of(problem.as_ref(), key);
                (!value.is_empty()).then_some(value)
            };
            return Err(ApiError::Refused {
                status,
                title: field("title").unwrap_or_else(|| response.reason().to_owned()),
                detail: field("detail").unwrap_or_default(),
            });
        }
        tree.map_err(|e| ApiError::Malformed(e.to_string()))?
            .ok_or_else(|| ApiError::Malformed("corpo vazio".to_owned()))
    }

    /// `POST /api{path}` com `fields` como objeto JSON. "Não existe mais" (404 com aviso) é uma escrita aceita, de aviso de atenção.
    ///
    /// # Errors
    /// [`WriteError::Refused`] se o formulário foi recusado (422); [`WriteError::Failed`] nos demais casos.
    pub fn post(&self, path: &str, fields: &[(&str, &str)]) -> Result<Written, WriteError> {
        let mut object = Map::new();
        for (name, value) in fields {
            object.insert(*name, Node::Text((*value).to_owned()));
        }
        let body = json::write(&Node::Map(object))
            .map_err(|e| WriteError::Failed(ApiError::Malformed(e.to_string())))?;
        let response = self
            .client
            .post(
                &format!("{}/api{path}", self.base),
                MediaType::ApplicationJson,
                body.as_bytes(),
            )
            .map_err(|e| WriteError::Failed(ApiError::Offline(e)))?;
        let status = response.status();
        let tree = json::tree(&response.text()).ok().flatten();
        if status == 422 {
            let errors = tree
                .as_ref()
                .and_then(|tree| tree.get("errors"))
                .and_then(Node::as_map)
                .map(|map| {
                    map.iter()
                        .filter_map(|(key, value)| Some((key.to_owned(), value.scalar_text()?)))
                        .collect()
                })
                .unwrap_or_default();
            return Err(WriteError::Refused(errors));
        }
        let accepted = (200..300).contains(&status) || status == 404;
        if accepted && let Some(written) = tree.as_ref().and_then(written_of) {
            return Ok(written);
        }
        Err(WriteError::Failed(ApiError::Refused {
            status,
            title: response.reason().to_owned(),
            detail: text_of(tree.as_ref(), "detail"),
        }))
    }

    /// `GET /api/contas`: o plano de contas em ordem de árvore.
    ///
    /// # Errors
    /// Como [`Api::get`], mais [`ApiError::Malformed`] se faltar `rows`.
    pub fn accounts(&self) -> Result<Vec<Account>, ApiError> {
        accounts_of(&self.get("/contas")?)
    }

    /// Um formulário de conta: `/contas/novo`, `/contas/{id}/novo` (subconta) ou `/contas/{id}/editar`.
    ///
    /// # Errors
    /// Como [`Api::get`].
    pub fn account_form(&self, path: &str) -> Result<Form, ApiError> {
        let tree = self.get(path)?;
        let values = tree
            .get("values")
            .and_then(Node::as_map)
            .map(|map| {
                map.iter()
                    .filter_map(|(key, value)| Some((key.to_owned(), value.scalar_text()?)))
                    .collect()
            })
            .unwrap_or_default();
        Ok(Form {
            values,
            types: options_of(Some(&tree), "types"),
            parents: options_of(Some(&tree), "parents"),
        })
    }

    /// `GET /api/configuracao`: os tempos da interface.
    ///
    /// # Errors
    /// Como [`Api::get`].
    pub fn settings(&self) -> Result<Settings, ApiError> {
        let tree = self.get("/configuracao")?;
        let values = tree
            .get("values")
            .and_then(Node::as_map)
            .map(|map| {
                map.iter()
                    .filter_map(|(key, value)| Some((key.to_owned(), value.scalar_text()?)))
                    .collect()
            })
            .unwrap_or_default();
        Ok(Settings {
            values,
            min: text_of(Some(&tree), "min").parse().unwrap_or(1),
            max: text_of(Some(&tree), "max").parse().unwrap_or(60),
        })
    }

    /// `GET /api/contas/{id}/excluir`: o que a exclusão leva junto.
    ///
    /// # Errors
    /// Como [`Api::get`].
    pub fn deletion(&self, id: &str) -> Result<Deletion, ApiError> {
        let tree = self.get(&format!("/contas/{id}/excluir"))?;
        Ok(Deletion {
            path: text_of(Some(&tree), "path"),
            below: tree
                .get("below")
                .and_then(Node::as_list)
                .unwrap_or_default()
                .iter()
                .filter_map(Node::scalar_text)
                .collect(),
            transactions: text_of(Some(&tree), "transactions").parse().unwrap_or(0),
            targets: options_of(Some(&tree), "targets"),
        })
    }
}

/// Lê `{"rows": [...]}` do plano de contas.
fn accounts_of(tree: &Node) -> Result<Vec<Account>, ApiError> {
    let rows = tree
        .get("rows")
        .and_then(Node::as_list)
        .ok_or_else(|| ApiError::Malformed("faltou `rows` em /api/contas".to_owned()))?;
    Ok(rows
        .iter()
        .map(|row| {
            let text = |key: &str| text_of(Some(row), key);
            let flag = |key: &str| text(key) == "true";
            Account {
                id: text("id"),
                parent: text("parent"),
                depth: text("depth").parse().unwrap_or(0),
                name: text("name"),
                label: text("label"),
                branch: flag("branch"),
                kind: text("type"),
                inactive: flag("inactive"),
                group: flag("group"),
                editable: flag("editable"),
                freeze: match text("freeze").as_str() {
                    "own" => Freeze::Own,
                    "inherited" => Freeze::Inherited,
                    _ => Freeze::None,
                },
            }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_chart() {
        let text = r#"{"rows":[{"id":"1","parent":"","depth":0,"name":"Ativo","label":"Ativo","branch":true,"type":"Ativo","inactive":false,"group":true,"editable":false,"freeze":"none"},
            {"id":"2","parent":"1","depth":1,"name":"Banco","label":"Ativo > Banco","branch":false,"type":"Ativo","inactive":true,"group":false,"editable":true,"freeze":"own"}]}"#;
        let tree = json::tree(text).ok().flatten().unwrap_or_default();
        let accounts = accounts_of(&tree).unwrap_or_default();
        assert_eq!(accounts.len(), 2);
        assert_eq!(
            (
                accounts[1].depth,
                accounts[1].name.as_str(),
                accounts[1].freeze
            ),
            (1, "Banco", Freeze::Own)
        );
        assert!(accounts[0].group && accounts[0].branch && accounts[0].freeze == Freeze::None);
        assert!(accounts[1].editable && accounts[1].inactive);
    }

    #[test]
    fn missing_rows_is_malformed() {
        let tree = json::tree("{}").ok().flatten().unwrap_or_default();
        assert!(matches!(accounts_of(&tree), Err(ApiError::Malformed(_))));
    }

    #[test]
    fn reads_a_written_notice() {
        let text = r#"{"notice":{"level":"warning","text":"O item não existe mais.","href":null,"link":null},"changed":null,"reload":true}"#;
        let tree = json::tree(text).ok().flatten().unwrap_or_default();
        let written = written_of(&tree).unwrap_or_else(|| Written {
            notice: Notice {
                level: Level::Info,
                text: String::new(),
            },
            changed: None,
            reload: false,
        });
        assert_eq!(written.notice.level, Level::Warning);
        assert_eq!(written.changed, None);
        assert!(written.reload);
    }

    #[test]
    fn reads_the_options_of_a_form() {
        let text = r#"{"types":[{"value":"BANK","label":"Banco"}],"parents":[]}"#;
        let tree = json::tree(text).ok().flatten().unwrap_or_default();
        assert_eq!(
            options_of(Some(&tree), "types"),
            vec![Opt {
                value: "BANK".into(),
                label: "Banco".into()
            }]
        );
        assert!(options_of(Some(&tree), "parents").is_empty());
    }

    #[test]
    fn offline_server_is_reported() {
        let error = Api::new("http://127.0.0.1:1").get("/contas").unwrap_err();
        assert!(matches!(error, ApiError::Offline(_)), "{error}");
        let write = Api::new("http://127.0.0.1:1").post("/contas", &[("name", "x")]);
        assert!(matches!(
            write,
            Err(WriteError::Failed(ApiError::Offline(_)))
        ));
    }
}
