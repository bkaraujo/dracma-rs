//! Aplicação desktop GTK 4 do DRACMA, cliente HTTP da API JSON.

mod accounts;
mod api;
mod config;
mod font;
mod prefs;
mod screen;
mod settings;
mod shell;
mod theme;
mod tree;

use br_commons::gui::gtk;
use br_commons::logger;

fn main() {
    logger::init();
    logger::log_panics();
    font::load();
    let config = config::Config::load();
    let status = gtk::run("br.comunidade.dracma.desktop", move |app| {
        shell::build(app, &config)
    });
    std::process::exit(status);
}
