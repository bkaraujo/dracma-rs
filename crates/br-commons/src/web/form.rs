//! Corpo `application/x-www-form-urlencoded`, multivalorado (`br.commons.web.server.Form`).

use crate::locale::{ErrorKey, Errors};
use crate::protocol::http::message::percent_decode;
use std::collections::BTreeMap;

/// Os campos de um formulário; nome repetido guarda todos os valores, na ordem.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Form {
    values: BTreeMap<String, Vec<String>>,
}

impl Form {
    /// Lê `a=1&b=2&a=3`.
    ///
    /// # Errors
    /// Percent-encoding inválido.
    pub fn parse(encoded: &str) -> Result<Self, String> {
        let mut values: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for pair in encoded.split('&').filter(|pair| !pair.is_empty()) {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            let decode = |text| {
                percent_decode(text, true).map_err(|cause| {
                    Errors::message(ErrorKey::MalformedForm, &[cause.into()])
                        .value()
                        .to_owned()
                })
            };
            values
                .entry(decode(name)?)
                .or_default()
                .push(decode(value)?);
        }
        Ok(Self { values })
    }

    /// O primeiro valor de `name`.
    pub fn first(&self, name: &str) -> Option<&str> {
        self.values.get(name)?.first().map(String::as_str)
    }

    /// O primeiro valor de `name`, ou vazio.
    pub fn value(&self, name: &str) -> &str {
        self.first(name).unwrap_or("")
    }

    /// Todos os valores de `name`.
    pub fn all(&self, name: &str) -> &[String] {
        self.values.get(name).map_or(&[], Vec::as_slice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_url_encoded_forms_with_repeated_fields() {
        let form = Form::parse("a=1&b=um+dois&a=3&c&d=%C3%A9").unwrap();
        assert_eq!(form.first("a"), Some("1"));
        assert_eq!(form.all("a"), ["1", "3"]);
        assert_eq!(form.value("b"), "um dois");
        assert_eq!(form.value("c"), "");
        assert_eq!(form.value("d"), "é");
        assert_eq!(form.first("z"), None);
        assert!(form.all("z").is_empty());
    }

    #[test]
    fn malformed_encoding_is_an_error() {
        assert!(Form::parse("a=%zz").is_err());
    }
}
