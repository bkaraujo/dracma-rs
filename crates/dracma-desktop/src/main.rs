//! O executável `dracma-desktop`: só o cliente (o mesmo que `dracma` com `dracma.mode: client`).

fn main() {
    br_commons::logger::init();
    br_commons::logger::log_panics();
    let file = dracma_desktop::config_path(std::env::args().skip(1));
    std::process::exit(dracma_desktop::run(&file, None));
}
