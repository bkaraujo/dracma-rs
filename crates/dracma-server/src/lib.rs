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

pub use config::{DEFAULT_FILE, ENVIRONMENT};

use br_commons::web::WebServer;
use config::Configuration;
use context::Dracma;
use std::net::{Ipv4Addr, TcpListener};
use std::path::{Path, PathBuf};

/// O servidor no ar, com o que o mantém vivo.
pub struct Running {
    server: WebServer,
    _dracma: Dracma,
}

impl Running {
    /// A porta em que atende (em `localhost`).
    pub fn port(&self) -> u16 {
        self.server.port()
    }

    /// Para o servidor.
    pub fn stop(&self) {
        self.server.stop();
    }
}

/// O arquivo de configuração: `--config` dos `args`, senão `DRACMA_CONFIG`, senão `./application.yaml`.
pub fn config_path(args: impl Iterator<Item = String>) -> PathBuf {
    Configuration::path(
        config_argument(args).as_deref(),
        std::env::var(config::ENVIRONMENT).ok().as_deref(),
    )
}

/// Registra as mensagens do servidor. Chamar uma vez, antes de [`start`] ou [`run`].
pub fn init() {
    l10n::register();
}

/// Sobe e segura o processo (modo `server`); só volta em falha de partida ou, sem `dracma.server.web.port`, sem servidor.
///
/// # Errors
/// Configuração inválida, banco inalcançável ou esquema desconhecido.
pub fn run(path: &Path) -> Result<(), String> {
    let configuration = Configuration::load(path)?;
    if let Some(running) = start_with(&configuration, Port::Configured)? {
        // Segura o processo vivo.
        let _running = running;
        loop {
            std::thread::park();
        }
    }
    Ok(())
}

/// Sobe o servidor para o modo `standalone`: a porta de `dracma.server.web.port` se estiver livre, senão (ou sem a
/// chave) uma livre, sempre só em `localhost`. Volta com o servidor já atendendo.
///
/// # Errors
/// Configuração inválida, banco inalcançável ou esquema desconhecido.
pub fn start(path: &Path) -> Result<Running, String> {
    let configuration = Configuration::load(path)?;
    start_with(&configuration, Port::FreeIfBusy)?.ok_or_else(|| "o servidor não subiu".to_owned())
}

/// Como escolher a porta.
enum Port {
    /// A configurada; ocupada, é falha; ausente, não sobe servidor.
    Configured,
    /// A configurada se livre; senão uma livre.
    FreeIfBusy,
}

fn start_with(configuration: &Configuration, port: Port) -> Result<Option<Running>, String> {
    for (package, level) in configuration.log_levels()? {
        if package == config::GLOBAL_LEVEL {
            br_commons::logger::set_level(level);
        } else {
            br_commons::logger::set_package_level(&package, level);
        }
    }
    let database = configuration.database()?;
    let configured = configuration.web_port()?;
    let dracma = Dracma::open(&database)?;
    br_commons::info!(
        "Database {} verified (schema {})",
        database.connection.database,
        database.schema.as_deref().unwrap_or("default")
    );
    let port = match (port, configured) {
        (Port::Configured, Some(port)) => port,
        (Port::Configured, None) => {
            br_commons::info!(
                "No dracma.server.web.port in {}: no server",
                configuration.file().display()
            );
            return Ok(None);
        }
        (Port::FreeIfBusy, configured) => free_port(configured),
    };
    let server = dracma.server(port);
    server.start()?;
    br_commons::info!("API on http://localhost:{}", server.port());
    Ok(Some(Running {
        server,
        _dracma: dracma,
    }))
}

/// `wanted` se der para abrir em `localhost`; senão uma porta livre escolhida pelo sistema.
fn free_port(wanted: Option<u16>) -> u16 {
    let free = |port: u16| {
        TcpListener::bind((Ipv4Addr::LOCALHOST, port))
            .and_then(|listener| listener.local_addr())
            .map(|address| address.port())
            .ok()
    };
    if let Some(port) = wanted.filter(|port| *port != 0).and_then(free) {
        return port;
    }
    free(0).unwrap_or(0)
}

/// O arquivo de `--config <arquivo>` ou `--config=<arquivo>`.
pub fn config_argument(mut args: impl Iterator<Item = String>) -> Option<String> {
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
