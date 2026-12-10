//! O executável `dracma`: um só aplicativo com três modos, escolhidos por `dracma.mode` do `application.yaml`.
//!
//! - `server`: só a API (porta `dracma.server.web.port`).
//! - `client`: só a janela, consumindo `dracma.client.api.server`.
//! - `standalone`: a API em `localhost` (a porta configurada, ou uma livre se ocupada) e a janela apontada para ela.
//!
//! Linha de comando: `dracma [--config <arquivo>] [--mode client|server|standalone]`. O arquivo vem de `--config`,
//! senão de `DRACMA_CONFIG`, senão de `./application.yaml`; o modo, de `--mode`, senão de `DRACMA_MODE`, senão de
//! `dracma.mode`, senão `client`.

mod mode;

use mode::Mode;
use std::process::ExitCode;

fn main() -> ExitCode {
    br_commons::logger::init();
    br_commons::logger::log_panics();
    match start(std::env::args().skip(1).collect()) {
        Ok(status) => ExitCode::from(status),
        Err(message) => {
            br_commons::error!("{message}");
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn start(args: Vec<String>) -> Result<u8, String> {
    let file = dracma_desktop::config_path(args.clone().into_iter());
    let mode = Mode::resolve(
        mode::argument(args.into_iter()).as_deref(),
        std::env::var(mode::VARIABLE).ok().as_deref(),
        &file,
    )?;
    match mode {
        Mode::Server => {
            dracma_server::init();
            dracma_server::run(&file)?;
            Ok(0)
        }
        Mode::Client => Ok(exit_code(dracma_desktop::run(&file, None))),
        Mode::Standalone => {
            dracma_server::init();
            let running = dracma_server::start(&file)?;
            let url = format!("http://localhost:{}", running.port());
            br_commons::info!("Standalone: desktop using {url}");
            let status = dracma_desktop::run(&file, Some(&url));
            running.stop();
            Ok(exit_code(status))
        }
    }
}

fn exit_code(status: i32) -> u8 {
    u8::try_from(status).unwrap_or(1)
}
