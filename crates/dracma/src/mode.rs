//! O modo de execução: `dracma.mode` do `application.yaml`, ou `--mode`/`DRACMA_MODE`.

use br_commons::lang::yaml;
use br_commons::serializer::Serializer;
use std::path::Path;

/// A variável de ambiente com o modo.
pub const VARIABLE: &str = "DRACMA_MODE";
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

    /// O modo: `argument` (`--mode`), senão `environment` (`DRACMA_MODE`), senão `dracma.mode` de `file`, senão `client`.
    ///
    /// # Errors
    /// Um valor que não é um modo, dizendo de onde veio.
    pub fn resolve(
        argument: Option<&str>,
        environment: Option<&str>,
        file: &Path,
    ) -> Result<Self, String> {
        let from_file = file
            .is_file()
            .then(|| yaml::from_path(Some(file)))
            .and_then(|document| document.raw(KEY).and_then(|node| node.scalar_text()));
        let sources = [
            (argument.map(str::to_owned), "--mode".to_owned()),
            (environment.map(str::to_owned), VARIABLE.to_owned()),
            (from_file, format!("{KEY} de {}", file.display())),
        ];
        for (value, origin) in sources {
            match value
                .as_deref()
                .map(str::trim)
                .filter(|text| !text.is_empty())
            {
                Some(text) => {
                    return Self::parse(text).ok_or_else(|| {
                        format!(
                            "Modo inválido `{text}` em {origin}: use client, server ou standalone"
                        )
                    });
                }
                None => continue,
            }
        }
        Ok(Self::Client)
    }
}

/// O valor de `--mode <modo>` ou `--mode=<modo>`.
pub fn argument(mut args: impl Iterator<Item = String>) -> Option<String> {
    while let Some(arg) = args.next() {
        if arg == "--mode" {
            return args.next();
        }
        if let Some(value) = arg.strip_prefix("--mode=") {
            return Some(value.to_owned());
        }
    }
    None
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
            assert_eq!(Mode::resolve(None, None, &path), Ok(mode), "{text}");
            let _ = std::fs::remove_file(path);
        }
        assert_eq!(
            Mode::resolve(None, None, Path::new("/nao/existe.yaml")),
            Ok(Mode::Client)
        );
    }

    #[test]
    fn the_argument_beats_the_environment_which_beats_the_file() {
        let path = file("order", "dracma:\n  mode: server\n");
        assert_eq!(
            Mode::resolve(Some("client"), Some("standalone"), &path),
            Ok(Mode::Client)
        );
        assert_eq!(
            Mode::resolve(Some(" "), Some("standalone"), &path),
            Ok(Mode::Standalone)
        );
        assert_eq!(Mode::resolve(None, None, &path), Ok(Mode::Server));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn an_unknown_mode_fails_naming_the_source() {
        let error = Mode::resolve(Some("nuvem"), None, Path::new("x.yaml")).unwrap_err();
        assert!(
            error.contains("`nuvem`") && error.contains("--mode"),
            "{error}"
        );
        let path = file("bad", "dracma:\n  mode: ambos\n");
        let error = Mode::resolve(None, None, &path).unwrap_err();
        assert!(error.contains("dracma.mode"), "{error}");
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn the_mode_argument_has_two_forms() {
        let args = |list: &[&str]| list.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>();
        assert_eq!(
            argument(args(&["--mode", "server"]).into_iter()),
            Some("server".to_owned())
        );
        assert_eq!(
            argument(args(&["--config", "a", "--mode=client"]).into_iter()),
            Some("client".to_owned())
        );
        assert_eq!(argument(args(&[]).into_iter()), None);
    }
}
