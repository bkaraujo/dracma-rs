//! O modo de execução: `dracma.mode` do `application.yaml`, e só dele.

use br_commons::lang::yaml;
use br_commons::serializer::Serializer;
use std::path::Path;

/// A chave do arquivo.
const KEY: &str = "dracma.mode";

/// Como o aplicativo roda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Só a janela, consumindo a API de `dracma.client.api.server`.
    Client,
    /// Só a API, na porta de `dracma.server.web.port`.
    Server,
    /// A API em `localhost` e a janela apontada para ela.
    Standalone,
}

impl Mode {
    /// `client`, `server` ou `standalone` (sem diferenciar maiúsculas).
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "client" => Some(Self::Client),
            "server" => Some(Self::Server),
            "standalone" => Some(Self::Standalone),
            _ => None,
        }
    }

    /// O modo de `dracma.mode` de `file`; sem o arquivo ou sem a chave, `client`. Argumento e ambiente não mudam o modo.
    ///
    /// # Errors
    /// Um valor que não é um modo.
    pub fn resolve(file: &Path) -> Result<Self, String> {
        let value = file
            .is_file()
            .then(|| yaml::from_path(Some(file)))
            .and_then(|document| document.raw(KEY).and_then(|node| node.scalar_text()));
        match value
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
        {
            Some(text) => Self::parse(text).ok_or_else(|| {
                format!(
                    "Modo inválido `{text}` em {KEY} de {}: use client, server ou standalone",
                    file.display()
                )
            }),
            None => Ok(Self::Client),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn file(name: &str, text: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("dracma-mode-{name}-{}.yaml", std::process::id()));
        std::fs::write(&path, text).unwrap();
        path
    }

    #[test]
    fn the_file_gives_the_mode_and_the_default_is_client() {
        for (index, (text, mode)) in [
            ("dracma:\n  mode: server # só a API\n", Mode::Server),
            ("dracma:\n  mode: standalone\n", Mode::Standalone),
            ("dracma:\n  mode: client\n", Mode::Client),
            ("dracma:\n  mode: Server\n", Mode::Server),
            ("dracma:\n  logger:\n    level: info\n", Mode::Client),
        ]
        .into_iter()
        .enumerate()
        {
            let path = file(&format!("file{index}"), text);
            assert_eq!(Mode::resolve(&path), Ok(mode), "{text}");
            let _ = std::fs::remove_file(path);
        }
        assert_eq!(
            Mode::resolve(Path::new("/nao/existe.yaml")),
            Ok(Mode::Client)
        );
    }

    #[test]
    fn an_unknown_mode_fails_naming_the_key() {
        let path = file("bad", "dracma:\n  mode: ambos\n");
        let error = Mode::resolve(&path).unwrap_err();
        assert!(
            error.contains("`ambos`") && error.contains("dracma.mode"),
            "{error}"
        );
        let _ = std::fs::remove_file(path);
    }
}
