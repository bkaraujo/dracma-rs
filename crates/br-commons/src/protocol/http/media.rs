//! Tipos de mídia (`br.commons.protocol.http.MediaType`).

use crate::strings;

/// Formato do corpo de uma mensagem HTTP. [`MediaType::value`] é o nome MIME, como vai na rede e no OpenAPI;
/// [`MediaType::content_type`] é o valor completo do cabeçalho.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MediaType {
    /// `application/json`.
    ApplicationJson,
    /// `application/xml`.
    ApplicationXml,
    /// `text/html`.
    TextHtml,
    /// `text/plain`.
    TextPlain,
    /// `text/xml`.
    TextXml,
    /// `text/event-stream`.
    TextEventStream,
    /// `text/javascript`.
    TextJavascript,
    /// `application/x-www-form-urlencoded`.
    UrlEncoded,
    /// `multipart/form-data`.
    MultipartFormData,
    /// `multipart/mixed`.
    MultipartMixed,
}

impl MediaType {
    const ALL: [MediaType; 10] = [
        Self::ApplicationJson,
        Self::ApplicationXml,
        Self::TextHtml,
        Self::TextPlain,
        Self::TextXml,
        Self::TextEventStream,
        Self::TextJavascript,
        Self::UrlEncoded,
        Self::MultipartFormData,
        Self::MultipartMixed,
    ];

    /// O nome MIME.
    pub fn value(self) -> &'static str {
        match self {
            Self::ApplicationJson => "application/json",
            Self::ApplicationXml => "application/xml",
            Self::TextHtml => "text/html",
            Self::TextPlain => "text/plain",
            Self::TextXml => "text/xml",
            Self::TextEventStream => "text/event-stream",
            Self::TextJavascript => "text/javascript",
            Self::UrlEncoded => "application/x-www-form-urlencoded",
            Self::MultipartFormData => "multipart/form-data",
            Self::MultipartMixed => "multipart/mixed",
        }
    }

    /// O valor de `Content-Type`: o nome MIME com `charset=utf-8`. Multipart sai sem parâmetro: o `boundary` é de
    /// quem monta o corpo.
    pub fn content_type(self) -> String {
        match self {
            Self::MultipartFormData | Self::MultipartMixed => self.value().to_owned(),
            _ => format!("{}; charset=utf-8", self.value()),
        }
    }

    /// O tipo nomeado por um `Content-Type`, ignorando parâmetros (`charset`, `boundary`) e caixa; `None` se o
    /// cabeçalho falta ou o tipo não está aqui.
    pub fn from_content_type(content_type: Option<&str>) -> Option<Self> {
        let content_type = content_type?;
        let name = content_type.split(';').next().unwrap_or_default();
        let name = strings::lower(name.trim());
        Self::ALL.into_iter().find(|kind| kind.value() == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_type_ignores_parameters_and_case() {
        assert_eq!(
            MediaType::from_content_type(Some("Application/JSON; charset=utf-8")),
            Some(MediaType::ApplicationJson)
        );
        assert_eq!(
            MediaType::from_content_type(Some("multipart/form-data; boundary=x")),
            Some(MediaType::MultipartFormData)
        );
        assert_eq!(
            MediaType::from_content_type(Some(" text/plain ")),
            Some(MediaType::TextPlain)
        );
    }

    #[test]
    fn absent_or_unknown_content_type_is_none() {
        assert_eq!(MediaType::from_content_type(None), None);
        assert_eq!(MediaType::from_content_type(Some("application/pdf")), None);
    }

    #[test]
    fn header_value_carries_charset_except_for_multipart() {
        assert_eq!(
            MediaType::TextPlain.content_type(),
            "text/plain; charset=utf-8"
        );
        assert_eq!(MediaType::MultipartMixed.content_type(), "multipart/mixed");
    }
}
