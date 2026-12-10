//! O executável `dracma-server`: só a API (o mesmo que `dracma` com `dracma.mode: server`).

use std::process::ExitCode;

fn main() -> ExitCode {
    br_commons::logger::init();
    br_commons::logger::log_panics();
    dracma_server::init();
    match dracma_server::run(&dracma_server::config_path(std::env::args().skip(1))) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            br_commons::error!("{message}");
            ExitCode::FAILURE
        }
    }
}
