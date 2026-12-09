//! Configuração do desktop: onde está o servidor da API.
//!
//! Ordem: variável `DRACMA_SERVER` (URL completa); `web.port` do `application.yaml` (o de `DRACMA_CONFIG` ou o do diretório
//! atual), em `localhost`; porta 9000.

use br_commons::lang::yaml;
use br_commons::serializer::Serializer;
use std::env;
use std::path::PathBuf;

/// Variável com a URL do servidor.
pub const SERVER_VARIABLE: &str = "DRACMA_SERVER";
/// Variável com o caminho do `application.yaml`.
pub const CONFIG_VARIABLE: &str = "DRACMA_CONFIG";
const DEFAULT_PORT: i32 = 9000;

/// De onde veio a URL do servidor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// Da variável `DRACMA_SERVER`.
    Variable,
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
        Self::from(env::var(SERVER_VARIABLE).ok().as_deref(), &file)
    }

    /// A configuração de `variable` (valor de `DRACMA_SERVER`) e do arquivo `file`.
    pub fn from(variable: Option<&str>, file: &std::path::Path) -> Self {
        if let Some(url) = variable.map(str::trim).filter(|url| !url.is_empty()) {
            return Self {
                server: url.trim_end_matches('/').to_owned(),
                origin: Origin::Variable,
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
    fn default_without_variable_or_file() {
        let config = Config::from(None, Path::new("/nao/existe.yaml"));
        assert_eq!(config.server, "http://localhost:9000");
        assert_eq!(config.origin, Origin::Default);
    }
}
