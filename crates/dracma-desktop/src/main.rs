//! Aplicação desktop GTK 4 do DRACMA, cliente HTTP da API JSON.

mod accounts;
mod api;
mod budget;
mod closing;
mod config;
mod entry;
mod font;
mod importing;
mod installments;
mod link;
mod new_entry;
mod prefs;
mod projects;
mod reports;
mod rules;
mod screen;
mod settings;
mod shell;
mod statement;
mod theme;
mod tree;
mod ui;

use br_commons::gui::gtk;
use br_commons::logger;

fn main() {
    logger::init();
    apply_log_levels();
    logger::log_panics();
    font::load();
    let config = config::Config::load();
    let status = gtk::run(&shell::application_id(), move |app| {
        shell::build(app, &config)
    });
    std::process::exit(status);
}

/// O nível de log do `config.yaml` (`logger.level` e `logger.<pacote>: NÍVEL`). As variáveis de ambiente
/// `BR_COMMONS_LOG_LEVEL(S)`, quando definidas, mandam mais que o arquivo.
fn apply_log_levels() {
    let (global, packages) = prefs::log_levels();
    if let Some(text) = global {
        if std::env::var_os(logger::LEVEL_VARIABLE).is_some() {
            // O ambiente já foi aplicado por `logger::init`.
        } else if let Some(level) = logger::LogLevel::parse(&text) {
            logger::set_level(level);
        } else {
            eprintln!("Nível de log inválido em config.yaml (logger.level): {text}");
        }
    }
    if std::env::var_os(logger::LEVELS_VARIABLE).is_some() {
        return;
    }
    for (package, text) in packages {
        match logger::LogLevel::parse(&text) {
            Some(level) => logger::set_package_level(&package, level),
            None => eprintln!("Nível de log inválido em config.yaml (logger.{package}): {text}"),
        }
    }
}
