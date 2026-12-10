//! Configuração do desktop: onde está o servidor da API.
//!
//! Ordem: servidor próprio do modo `standalone` (o app o subiu, localhost e a porta em uso); variável `DRACMA_SERVER`
//! (URL completa); `dracma.client.api.server` do `application.yaml`; `dracma.server.web.port` do mesmo arquivo, em
//! `localhost`; porta 9000. Sem a chave `api.server`, o app a grava no arquivo com o endereço em uso, para ficar à vista
//! e editável; o endereço do `standalone` nunca é gravado.

use br_commons::lang::yaml;
use br_commons::serializer::Serializer;
use std::env;
use std::path::{Path, PathBuf};

/// Variável com a URL do servidor.
pub const SERVER_VARIABLE: &str = "DRACMA_SERVER";
const DEFAULT_PORT: i32 = 9000;
/// A chave do endereço em `dracma.client`.
const SAVED_KEY: &str = "api.server";
/// A porta do servidor no `application.yaml`.
const PORT_KEY: &str = "dracma.server.web.port";

/// De onde veio a URL do servidor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// Do servidor que o modo `standalone` subiu.
    Standalone,
    /// Da variável `DRACMA_SERVER`.
    Variable,
    /// Da chave `dracma.client.api.server`.
    Saved,
    /// Do `dracma.server.web.port` do arquivo.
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
    /// Lê o ambiente e o `file`; `standalone` é a URL do servidor que o app subiu (vence tudo e não se grava).
    pub fn load(file: &Path, standalone: Option<&str>) -> Self {
        if let Some(server) = standalone {
            return Self {
                server: server.trim_end_matches('/').to_owned(),
                origin: Origin::Standalone,
            };
        }
        let saved = crate::prefs::read(SAVED_KEY);
        let config = Self::from_all(
            env::var(SERVER_VARIABLE).ok().as_deref(),
            saved.as_deref(),
            file,
        );
        // Primeira vez: deixa o endereço em uso no arquivo (a variável é temporária e não se grava).
        if saved.is_none()
            && config.origin != Origin::Variable
            && env::var_os("DRACMA_SNAPSHOT").is_none()
        {
            crate::prefs::write(SAVED_KEY, &config.server);
        }
        config
    }

    /// A configuração de `variable` (valor de `DRACMA_SERVER`) e do arquivo `file`, sem as preferências gravadas.
    #[cfg(test)]
    pub fn from(variable: Option<&str>, file: &Path) -> Self {
        Self::from_all(variable, None, file)
    }

    /// Como [`from`](Self::from), com `saved` (a chave `api.server`) entre a variável e a porta do arquivo.
    pub fn from_all(variable: Option<&str>, saved: Option<&str>, file: &Path) -> Self {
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
            if let Some(port) = document.as_int(PORT_KEY) {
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

    /// A porta do servidor próprio, para mostrar na interface; `None` fora do modo `standalone`.
    pub fn standalone_port(&self) -> Option<u16> {
        if self.origin != Origin::Standalone {
            return None;
        }
        self.server.rsplit_once(':')?.1.parse().ok()
    }

    /// Texto curto da origem, para a tela de configuração.
    pub fn origin_text(&self) -> String {
        match &self.origin {
            Origin::Standalone => "servidor próprio (modo standalone)".to_owned(),
            Origin::Variable => format!("variável {SERVER_VARIABLE}"),
            Origin::Saved => "dracma.client.api.server".to_owned(),
            Origin::File(path) => format!("{PORT_KEY} de {}", path.display()),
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
        assert_eq!(config.standalone_port(), None);
    }

    #[test]
    fn port_comes_from_the_file() {
        let path = std::env::temp_dir().join(format!("dracma-desktop-{}.yaml", std::process::id()));
        std::fs::write(&path, "dracma:\n  server:\n    web:\n      port: 9001\n")
            .unwrap_or_default();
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
    fn standalone_wins_over_everything_and_is_not_saved() {
        let config = Config::load(
            Path::new("/nao/existe.yaml"),
            Some("http://localhost:41234/"),
        );
        assert_eq!(config.server, "http://localhost:41234");
        assert_eq!(config.origin, Origin::Standalone);
        assert_eq!(config.standalone_port(), Some(41234));
    }

    #[test]
    fn default_without_variable_or_file() {
        let config = Config::from(None, Path::new("/nao/existe.yaml"));
        assert_eq!(config.server, "http://localhost:9000");
        assert_eq!(config.origin, Origin::Default);
    }
}
