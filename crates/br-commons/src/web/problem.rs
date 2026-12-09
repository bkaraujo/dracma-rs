//! Corpo de erro uniforme (`br.commons.web.ProblemDetail`, RFC 7807 simplificado).

use crate::protocol::http::Status;

/// O erro que a API devolve: nunca ponha CPF ou dado pessoal em `detail`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProblemDetail {
    /// O status.
    pub status: Status,
    /// O nome do status.
    pub title: String,
    /// O detalhe legível.
    pub detail: String,
    /// Chave de tradução do erro, se houver.
    pub key: Option<String>,
}

impl ProblemDetail {
    /// O problema de `status`, com a descrição padrão dele como detalhe.
    pub fn of(status: Status) -> Self {
        let detail = status.description();
        Self {
            title: status.name().to_owned(),
            status,
            detail,
            key: None,
        }
    }

    /// O problema de `status` com `detail`.
    pub fn with_detail(status: Status, detail: impl Into<String>) -> Self {
        Self {
            title: status.name().to_owned(),
            status,
            detail: detail.into(),
            key: None,
        }
    }

    /// O problema de `status` com `detail` e a chave `key`.
    pub fn with_key(status: Status, detail: impl Into<String>, key: impl Into<String>) -> Self {
        Self {
            key: Some(key.into()),
            ..Self::with_detail(status, detail)
        }
    }
}
