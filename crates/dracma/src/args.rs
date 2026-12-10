//! O arquivo de configuração indicado ao executável.

use std::path::PathBuf;

/// A variável de ambiente com o caminho do arquivo.
const VARIABLE: &str = "DRACMA_CONFIG";
/// O arquivo quando nada o indica.
const DEFAULT_FILE: &str = "application.yaml";

/// `--config <arquivo>` (ou `--config=<arquivo>`) dos `args`, senão `DRACMA_CONFIG`, senão `./application.yaml`.
pub fn config_path(args: impl Iterator<Item = String>) -> PathBuf {
    resolve(args, std::env::var(VARIABLE).ok())
}

/// Em branco conta como ausente.
fn resolve(mut args: impl Iterator<Item = String>, environment: Option<String>) -> PathBuf {
    let mut argument = None;
    while let Some(arg) = args.next() {
        if arg == "--config" {
            argument = args.next();
            break;
        }
        if let Some(file) = arg.strip_prefix("--config=") {
            argument = Some(file.to_owned());
            break;
        }
    }
    [argument, environment]
        .into_iter()
        .flatten()
        .map(|value| value.trim().to_owned())
        .find(|value| !value.is_empty())
        .map_or_else(|| PathBuf::from(DEFAULT_FILE), PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(args: &[&str], environment: Option<&str>) -> PathBuf {
        resolve(
            args.iter().map(|arg| (*arg).to_owned()),
            environment.map(str::to_owned),
        )
    }

    #[test]
    fn the_argument_beats_the_environment_which_beats_the_default() {
        let file = PathBuf::from;
        assert_eq!(
            path(&["--config", " a.yaml "], Some("b.yaml")),
            file("a.yaml")
        );
        assert_eq!(path(&["--config=c.yaml"], None), file("c.yaml"));
        assert_eq!(path(&["--config", " "], Some(" b.yaml")), file("b.yaml"));
        assert_eq!(path(&[], Some(" ")), file(DEFAULT_FILE));
        assert_eq!(path(&[], None), file(DEFAULT_FILE));
    }
}
