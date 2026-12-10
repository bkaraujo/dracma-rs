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

use br_commons::web::WebServer;
use config::Configuration;
use context::Dracma;
use std::net::{Ipv4Addr, TcpListener};
use std::path::Path;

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

/// A menor porta do modo `standalone`.
const STANDALONE_FIRST_PORT: u16 = 30_000;

/// Sobe o servidor para o modo `standalone`, só em `localhost`, numa porta a partir de [`STANDALONE_FIRST_PORT`]: a de
/// `dracma.server.web.port` se for uma delas e estiver livre, senão a primeira livre. Volta com o servidor já atendendo.
///
/// # Errors
/// Configuração inválida, banco inalcançável ou esquema desconhecido.
pub fn start(path: &Path) -> Result<Running, String> {
    let configuration = Configuration::load(path)?;
    start_with(&configuration, Port::Standalone)?.ok_or_else(|| "o servidor não subiu".to_owned())
}

/// Como escolher a porta.
enum Port {
    /// A configurada; ocupada, é falha; ausente, não sobe servidor.
    Configured,
    /// Uma de [`STANDALONE_FIRST_PORT`] em diante.
    Standalone,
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
        (Port::Standalone, configured) => standalone_port(configured)
            .ok_or_else(|| format!("nenhuma porta livre a partir de {STANDALONE_FIRST_PORT}"))?,
    };
    let server = dracma.server(port);
    server.start()?;
    br_commons::info!("API on http://localhost:{}", server.port());
    Ok(Some(Running {
        server,
        _dracma: dracma,
    }))
}

/// `wanted`, se for de [`STANDALONE_FIRST_PORT`] em diante e der para abrir em `localhost`; senão a primeira que der.
fn standalone_port(wanted: Option<u16>) -> Option<u16> {
    wanted
        .filter(|port| *port >= STANDALONE_FIRST_PORT)
        .into_iter()
        .chain(STANDALONE_FIRST_PORT..=u16::MAX)
        .find(|port| TcpListener::bind((Ipv4Addr::LOCALHOST, *port)).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_standalone_port_starts_at_30000_and_skips_busy_ones() {
        let low = standalone_port(Some(9000));
        assert!(
            low.is_some_and(|port| port >= STANDALONE_FIRST_PORT),
            "{low:?}"
        );

        let busy = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let taken = busy.local_addr().unwrap().port();
        let other = standalone_port(Some(taken));
        assert!(
            other.is_some_and(|port| port != taken && port >= STANDALONE_FIRST_PORT),
            "{other:?}"
        );
    }
}
