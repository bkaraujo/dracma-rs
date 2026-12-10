//! Aplicação desktop GTK 4 do DRACMA, cliente HTTP da API JSON. O modo `client` (e o desktop do `standalone`) do
//! executável `dracma`; [`run`] abre a janela.

mod client;
mod config;
mod font;
mod prefs;
mod screen;
mod shell;
mod theme;
mod tree;
mod ui;
mod views;

pub use config::SERVER_VARIABLE;

use br_commons::gui::gtk;
use br_commons::logger;
use std::path::Path;

/// O arquivo de configuração: `--config <arquivo>` (ou `--config=<arquivo>`) dos `args`, senão `DRACMA_CONFIG`, senão
/// `./application.yaml`.
pub fn config_path(args: impl Iterator<Item = String>) -> std::path::PathBuf {
    let mut args = args;
    let mut from_argument = None;
    while let Some(arg) = args.next() {
        if arg == "--config" {
            from_argument = args.next();
            break;
        }
        if let Some(file) = arg.strip_prefix("--config=") {
            from_argument = Some(file.to_owned());
            break;
        }
    }
    [from_argument, std::env::var("DRACMA_CONFIG").ok()]
        .into_iter()
        .flatten()
        .map(|value| value.trim().to_owned())
        .find(|value| !value.is_empty())
        .map_or_else(|| "application.yaml".into(), std::path::PathBuf::from)
}

/// Abre o desktop e só volta ao fechar a janela, com o código de saída. As preferências ficam em `dracma.client` de
/// `file` (o `application.yaml`). `server` é a URL de um servidor próprio (modo `standalone`); sem ele, o endereço vem
/// de `dracma.client.api.server`.
pub fn run(file: &Path, server: Option<&str>) -> i32 {
    prefs::init(file);
    if std::env::var_os("DRACMA_SNAPSHOT").is_none() {
        prefs::migrate();
    }
    apply_log_levels();
    font::load();
    let config = config::Config::load(file, server);
    gtk::run(&shell::application_id(), move |app| {
        shell::build(app, &config)
    })
}

/// O nível de log do arquivo (`dracma.logger.level` e `dracma.logger.<pacote>: NÍVEL`). As variáveis de ambiente
/// `BR_COMMONS_LOG_LEVEL(S)`, quando definidas, mandam mais que o arquivo.
fn apply_log_levels() {
    let (global, packages) = prefs::log_levels();
    if let Some(text) = global {
        if std::env::var_os(logger::LEVEL_VARIABLE).is_some() {
            // O ambiente já foi aplicado por `logger::init`.
        } else if let Some(level) = logger::LogLevel::parse(&text) {
            logger::set_level(level);
        } else {
            eprintln!("Nível de log inválido em application.yaml (dracma.logger.level): {text}");
        }
    }
    if std::env::var_os(logger::LEVELS_VARIABLE).is_some() {
        return;
    }
    for (package, text) in packages {
        match logger::LogLevel::parse(&text) {
            Some(level) => logger::set_package_level(&package, level),
            None => eprintln!(
                "Nível de log inválido em application.yaml (dracma.logger.{package}): {text}"
            ),
        }
    }
}
