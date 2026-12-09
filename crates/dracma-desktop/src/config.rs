//! Configuração do desktop: onde está o servidor da API.
//!
//! Ordem: variável `DRACMA_SERVER` (URL completa); `api.server` do `config.yaml` do usuário (`~/.config/dracma`);
//! `web.port` do `application.yaml` (o de `DRACMA_CONFIG` ou o do diretório atual), em `localhost`; porta 9000.
//! Sem a chave `api.server`, o app a grava no `config.yaml` com o endereço em uso, para ficar à vista e editável.

use br_commons::lang::yaml;
use br_commons::serializer::Serializer;
use std::env;
use std::path::PathBuf;

/// Variável com a URL do servidor.
pub const SERVER_VARIABLE: &str = "DRACMA_SERVER";
/// Variável com o caminho do `application.yaml`.
pub const CONFIG_VARIABLE: &str = "DRACMA_CONFIG";
const DEFAULT_PORT: i32 = 9000;
/// A chave do endereço no `config.yaml`.
const SAVED_KEY: &str = "api.server";

/// De onde veio a URL do servidor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// Da variável `DRACMA_SERVER`.
    Variable,
    /// Da chave `api.server` do `config.yaml`.
    Saved,
    /// Do `web.port` do arquivo.
    File(PathBuf),
    /// Do padrão.
    Default,
}

/// A configuração.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// URL base da API, sem barra final.
    pub server: String,
    /// De onde veio.
    pub origin: Origin,
}

impl Config {
    /// Lê o ambiente e o arquivo.
    pub fn load() -> Self {
        let file = env::var_os(CONFIG_VARIABLE)
            .map_or_else(|| PathBuf::from("application.yaml"), PathBuf::from);
        let saved = crate::prefs::read(SAVED_KEY);
        let config = Self::from_all(
            env::var(SERVER_VARIABLE).ok().as_deref(),
            saved.as_deref(),
            &file,
        );
        // Primeira vez: deixa o endereço em uso no `config.yaml` (a variável é temporária e não se grava).
        if saved.is_none()
            && config.origin != Origin::Variable
            && env::var_os("DRACMA_SNAPSHOT").is_none()
        {
            crate::prefs::write(SAVED_KEY, &config.server);
        }
        config
    }

    /// A configuração de `variable` (valor de `DRACMA_SERVER`) e do arquivo `file`, sem o `config.yaml` do usuário.
    #[cfg(test)]
    pub fn from(variable: Option<&str>, file: &std::path::Path) -> Self {
        Self::from_all(variable, None, file)
    }

    /// Como [`from`](Self::from), com `saved` (a chave `api.server` do `config.yaml`) entre a variável e o arquivo.
    pub fn from_all(variable: Option<&str>, saved: Option<&str>, file: &std::path::Path) -> Self {
        let url = |text: Option<&str>| {
            text.map(str::trim)
                .filter(|url| !url.is_empty())
                .map(|url| url.trim_end_matches('/').to_owned())
        };
        if let Some(server) = url(variable) {
            return Self {
                server,
                origin: Origin::Variable,
            };
        }
        if let Some(server) = url(saved) {
            return Self {
                server,
                origin: Origin::Saved,
            };
        }
        if file.is_file() {
            let document = yaml::from_path(Some(file));
            if let Some(port) = document.as_int("web.port") {
                return Self {
                    server: format!("http://localhost:{port}"),
                    origin: Origin::File(file.to_owned()),
                };
            }
        }
        Self {
            server: format!("http://localhost:{DEFAULT_PORT}"),
            origin: Origin::Default,
        }
    }

    /// Texto curto da origem, para a tela de configuração.
    pub fn origin_text(&self) -> String {
        match &self.origin {
            Origin::Variable => format!("variável {SERVER_VARIABLE}"),
            Origin::Saved => "api.server do config.yaml".to_owned(),
            Origin::File(path) => format!("web.port de {}", path.display()),
            Origin::Default => "padrão".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn variable_wins_and_loses_trailing_slash() {
        let config = Config::from(Some(" http://host:1234/ "), Path::new("/nao/existe.yaml"));
        assert_eq!(config.server, "http://host:1234");
        assert_eq!(config.origin, Origin::Variable);
    }

    #[test]
    fn port_comes_from_the_file() {
        let path = std::env::temp_dir().join(format!("dracma-desktop-{}.yaml", std::process::id()));
        std::fs::write(&path, "web:\n  port: 9001\n").unwrap_or_default();
        let config = Config::from(None, &path);
        let _ = std::fs::remove_file(&path);
        assert_eq!(config.server, "http://localhost:9001");
    }

    #[test]
    fn saved_address_beats_the_file_but_not_the_variable() {
        let file = Path::new("/nao/existe.yaml");
        let saved = Config::from_all(None, Some("http://servidor:8080/"), file);
        assert_eq!(saved.server, "http://servidor:8080");
        assert_eq!(saved.origin, Origin::Saved);
        let variable = Config::from_all(Some("http://v:1"), Some("http://servidor:8080"), file);
        assert_eq!(variable.server, "http://v:1");
        let blank = Config::from_all(None, Some("  "), file);
        assert_eq!(blank.origin, Origin::Default);
    }

    #[test]
    fn default_without_variable_or_file() {
        let config = Config::from(None, Path::new("/nao/existe.yaml"));
        assert_eq!(config.server, "http://localhost:9000");
        assert_eq!(config.origin, Origin::Default);
    }
}
