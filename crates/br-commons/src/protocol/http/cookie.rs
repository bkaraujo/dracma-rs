//! `Set-Cookie` (`br.commons.protocol.http.Cookie`).

use crate::locale::{ErrorKey, Errors};
use std::time::Duration;

/// Um `Set-Cookie`. O cookie de sessão da aplicação é [`Cookie::session`]: `HttpOnly`, `Secure`,
/// `SameSite=Strict` e `Path=/`, sem `Max-Age` (exige HTTPS: em `http://localhost` alguns navegadores o ignoram).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cookie {
    name: String,
    value: String,
    path: String,
    max_age: Option<Duration>,
    http_only: bool,
    secure: bool,
    same_site: String,
}

impl Cookie {
    /// Um cookie; CR, LF e `;` em nome, valor, caminho e `SameSite` são recusados.
    ///
    /// # Errors
    /// Algum componente com CR, LF ou `;`.
    pub fn new(
        name: &str,
        value: &str,
        path: &str,
        max_age: Option<Duration>,
        http_only: bool,
        secure: bool,
        same_site: &str,
    ) -> Result<Self, String> {
        for part in [name, value, path, same_site] {
            if part.contains(['\r', '\n', ';']) {
                return Err(
                    Errors::message(ErrorKey::InvalidCookie, &[name.trim().into()])
                        .value()
                        .to_owned(),
                );
            }
        }
        Ok(Self {
            name: name.to_owned(),
            value: value.to_owned(),
            path: path.to_owned(),
            max_age,
            http_only,
            secure,
            same_site: same_site.to_owned(),
        })
    }

    /// O cookie de sessão: `HttpOnly; Secure; SameSite=Strict; Path=/`.
    ///
    /// # Errors
    /// Nome ou valor com CR, LF ou `;`.
    pub fn session(name: &str, value: &str) -> Result<Self, String> {
        Self::new(name, value, "/", None, true, true, "Strict")
    }

    /// O cookie que apaga `name` no navegador (`Max-Age=0`).
    ///
    /// # Errors
    /// Nome com CR, LF ou `;`.
    pub fn expired(name: &str) -> Result<Self, String> {
        Self::new(name, "", "/", Some(Duration::ZERO), true, true, "Strict")
    }

    /// O nome.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// O valor.
    pub fn value(&self) -> &str {
        &self.value
    }

    /// A duração de vida, se houver.
    pub fn max_age(&self) -> Option<Duration> {
        self.max_age
    }

    /// O valor do cabeçalho `Set-Cookie`.
    pub fn header(&self) -> String {
        let mut header = format!("{}={}; Path={}", self.name, self.value, self.path);
        if let Some(max_age) = self.max_age {
            header.push_str(&format!("; Max-Age={}", max_age.as_secs()));
        }
        if self.http_only {
            header.push_str("; HttpOnly");
        }
        if self.secure {
            header.push_str("; Secure");
        }
        header.push_str("; SameSite=");
        header.push_str(&self.same_site);
        header
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_and_expired_cookies_write_their_attributes() {
        assert_eq!(
            Cookie::session("SID", "abc").unwrap().header(),
            "SID=abc; Path=/; HttpOnly; Secure; SameSite=Strict"
        );
        assert_eq!(
            Cookie::expired("SID").unwrap().header(),
            "SID=; Path=/; Max-Age=0; HttpOnly; Secure; SameSite=Strict"
        );
    }

    #[test]
    fn line_breaks_and_semicolons_are_refused() {
        assert!(Cookie::session("SID", "a\r\nSet-Cookie: x=y").is_err());
        assert!(Cookie::session("SID", "a;b").is_err());
        assert!(Cookie::new("SID", "a", "/\n", None, false, false, "Lax").is_err());
    }
}
