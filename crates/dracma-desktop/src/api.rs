//! Cliente da API JSON do servidor: GET e a tradução dos erros (`ProblemDetail`) para algo que a tela mostra.

use br_commons::lang::json;
use br_commons::protocol::http::HttpClient;
use br_commons::serializer::Node;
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
    /// Resposta que não é o JSON esperado.
    Malformed(String),
}

impl ApiError {
    /// Título curto para o aviso da tela.
    pub fn title(&self) -> String {
        match self {
            Self::Offline(_) => "Servidor indisponível".to_owned(),
            Self::Refused { status, title, .. } => format!("{status} {title}"),
            Self::Malformed(_) => "Resposta inesperada".to_owned(),
        }
    }

    /// Explicação para o aviso da tela.
    pub fn detail(&self) -> &str {
        match self {
            Self::Offline(cause) | Self::Malformed(cause) => cause,
            Self::Refused { detail, .. } => detail,
        }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.title(), self.detail())
    }
}

/// Uma conta do plano de contas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// Nível na árvore (0 = raiz).
    pub depth: usize,
    /// Nome.
    pub name: String,
    /// Nome do tipo (`Ativo`, `Despesa`...).
    pub kind: String,
    /// É um grupo (tem filhas)?
    pub group: bool,
    /// Inativa (ela mesma ou herdado)?
    pub frozen: bool,
}

/// O cliente da API.
#[derive(Debug, Clone)]
pub struct Api {
    base: String,
    client: HttpClient,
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
    /// [`ApiError`] por falha de rede, recusa do servidor ou corpo que não é JSON.
    pub fn get(&self, path: &str) -> Result<Node, ApiError> {
        let response = self
            .client
            .get(&format!("{}/api{path}", self.base))
            .map_err(ApiError::Offline)?;
        let body = response.text();
        let tree = json::tree(&body);
        let status = response.status();
        if !(200..300).contains(&status) {
            let problem = tree.ok().flatten();
            let field = |key: &str| {
                problem
                    .as_ref()
                    .and_then(|node| node.get(key))
                    .and_then(Node::scalar_text)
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

    /// `GET /api/contas`: o plano de contas em ordem de árvore.
    ///
    /// # Errors
    /// Como [`Api::get`], mais [`ApiError::Malformed`] se faltar `rows`.
    pub fn accounts(&self) -> Result<Vec<Account>, ApiError> {
        accounts_of(&self.get("/contas")?)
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
            let text = |key: &str| row.get(key).and_then(Node::scalar_text).unwrap_or_default();
            let flag = |key: &str| {
                row.get(key)
                    .and_then(Node::scalar_text)
                    .is_some_and(|v| v == "true")
            };
            Account {
                depth: text("depth").parse().unwrap_or(0),
                name: text("name"),
                kind: text("type"),
                group: flag("group"),
                frozen: text("freeze") != "none",
            }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_chart() {
        let text = r#"{"rows":[{"id":"1","parent":"","depth":0,"name":"Ativo","label":"Ativo","branch":false,"type":"Ativo","inactive":false,"group":true,"editable":false,"freeze":"none"},
            {"id":"2","parent":"1","depth":1,"name":"Banco","label":"Ativo > Banco","branch":true,"type":"Ativo","inactive":true,"group":false,"editable":true,"freeze":"own"}]}"#;
        let tree = json::tree(text).ok().flatten().unwrap_or_default();
        let accounts = accounts_of(&tree).unwrap_or_default();
        assert_eq!(accounts.len(), 2);
        assert_eq!(
            (
                accounts[1].depth,
                accounts[1].name.as_str(),
                accounts[1].frozen
            ),
            (1, "Banco", true)
        );
        assert!(accounts[0].group && !accounts[0].frozen);
    }

    #[test]
    fn missing_rows_is_malformed() {
        let tree = json::tree("{}").ok().flatten().unwrap_or_default();
        assert!(matches!(accounts_of(&tree), Err(ApiError::Malformed(_))));
    }

    #[test]
    fn offline_server_is_reported() {
        let error = Api::new("http://127.0.0.1:1").get("/contas").unwrap_err();
        assert!(matches!(error, ApiError::Offline(_)), "{error}");
    }
}
