//! Servidor JSON do DRACMA: API `/api/...`, config, verificação de esquema e orquestração
//! entre contextos (lançamento com projeto, confirmação de importação, relatórios, configurações).
//!
//! Serve as mesmas rotas e o mesmo JSON da API Java. Não migra o banco: recusa iniciar num esquema que não conhece
//! ([`schema`]).

mod api;
mod config;
mod context;
mod l10n;
mod schema;
#[cfg(test)]
mod testing;

use config::Configuration;
use context::Dracma;
use std::process::ExitCode;

fn main() -> ExitCode {
    br_commons::logger::init();
    br_commons::logger::log_panics();
    l10n::register();
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            br_commons::error!("{message}");
            ExitCode::FAILURE
        }
    }
}

/// Sobe e segura o processo; só volta em falha de partida.
fn run() -> Result<(), String> {
    let property = config_argument(std::env::args().skip(1));
    let path = Configuration::path(
        property.as_deref(),
        std::env::var(config::ENVIRONMENT).ok().as_deref(),
    );
    let configuration = Configuration::load(&path)?;
    for (package, level) in configuration.log_levels()? {
        if package == config::GLOBAL_LEVEL {
            br_commons::logger::set_level(level);
        } else {
            br_commons::logger::set_package_level(&package, level);
        }
    }
    let database = configuration.database()?;
    let port = configuration.web_port()?;
    let dracma = Dracma::open(&database)?;
    br_commons::info!(
        "Database {} verified (schema {})",
        database.connection.database,
        database.schema.as_deref().unwrap_or("default")
    );
    let Some(port) = port else {
        br_commons::info!(
            "No web.port in {}: no server",
            configuration.file().display()
        );
        return Ok(());
    };
    let server = dracma.server(port);
    server.start()?;
    loop {
        std::thread::park();
    }
}

/// O arquivo de `--config <arquivo>` ou `--config=<arquivo>`.
fn config_argument(mut args: impl Iterator<Item = String>) -> Option<String> {
    while let Some(arg) = args.next() {
        if arg == "--config" {
            return args.next();
        }
        if let Some(file) = arg.strip_prefix("--config=") {
            return Some(file.to_owned());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_comes_from_the_config_argument() {
        let args = |list: &[&str]| list.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>();
        assert_eq!(
            config_argument(args(&["--config", "a.yaml"]).into_iter()),
            Some("a.yaml".to_owned())
        );
        assert_eq!(
            config_argument(args(&["--config=b.yaml"]).into_iter()),
            Some("b.yaml".to_owned())
        );
        assert_eq!(config_argument(args(&[]).into_iter()), None);
    }
}
