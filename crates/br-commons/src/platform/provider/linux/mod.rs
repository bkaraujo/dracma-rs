//! Provider Linux: `/proc/net/tcp*` e `ioctl(TIOCGWINSZ)`.

use std::fs;
use std::path::PathBuf;

use crate::platform::{Dimension, FileSystem, Network, Terminal, ffi};

/// Diretórios do processo no Linux.
#[derive(Debug, Clone, Copy, Default)]
pub struct LinuxFileSystem;

impl FileSystem for LinuxFileSystem {
    fn start_dir(&self) -> PathBuf {
        std::env::current_dir().unwrap_or_default()
    }

    fn home_dir(&self) -> PathBuf {
        std::env::var_os("HOME").map_or_else(|| PathBuf::from("/"), PathBuf::from)
    }
}

/// Porta em uso lendo `/proc/net/tcp` e `/proc/net/tcp6`, só sockets em LISTEN.
#[derive(Debug, Clone, Copy, Default)]
pub struct LinuxNetwork;

/// Código de `TCP_LISTEN` na coluna `st`.
const TCP_LISTEN: &str = "0A";

impl Network for LinuxNetwork {
    fn is_port_in_use(&self, port: u16) -> bool {
        ["/proc/net/tcp", "/proc/net/tcp6"]
            .iter()
            .filter_map(|file| fs::read_to_string(file).ok())
            .any(|table| has_listener(&table, port))
    }
}

/// Se a tabela de `/proc/net/tcp` tem um socket em LISTEN na porta.
///
/// Linha: `sl local_address rem_address st ...`; `local_address` é `0100007F:1538` (porta em hexa) e
/// `st == 0A` é LISTEN. O cabeçalho não casa: sua coluna 3 é a palavra `st`.
fn has_listener(table: &str, port: u16) -> bool {
    table.lines().any(|line| {
        let fields: Vec<&str> = line.split_whitespace().collect();
        fields.len() >= 4
            && fields[3] == TCP_LISTEN
            && fields[1]
                .rsplit_once(':')
                .and_then(|(_, hex)| u16::from_str_radix(hex, 16).ok())
                == Some(port)
    })
}

/// Terminal Linux: tamanho por `ioctl(1, TIOCGWINSZ)`; modo raw (termios) não implementado.
#[derive(Debug, Clone, Copy, Default)]
pub struct LinuxTerminal;

impl Terminal for LinuxTerminal {
    fn dimension(&self) -> Dimension {
        ffi::window_size(1).map_or_else(Dimension::default, |(cols, rows)| Dimension {
            width: usize::from(cols),
            height: usize::from(rows),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    const TABLE: &str = "  sl  local_address rem_address   st tx_queue rx_queue\n\
   0: 0100007F:1538 00000000:0000 0A 00000000:00000000 00:00000000 00000000\n\
   1: 0100007F:1F90 0100007F:D2A0 06 00000000:00000000 03:000001A4 00000000\n";

    #[test]
    fn only_listen_state_counts() {
        assert!(has_listener(TABLE, 0x1538));
        assert!(!has_listener(TABLE, 0x1F90), "TIME_WAIT não é servidor");
        assert!(!has_listener(TABLE, 80));
        assert!(!has_listener("", 80));
    }

    #[test]
    fn sees_a_real_listener() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        assert!(LinuxNetwork.is_port_in_use(port));

        drop(listener);
        assert!(!LinuxNetwork.is_port_in_use(port));
    }

    #[test]
    fn dimension_is_empty_or_positive() {
        let dimension = LinuxTerminal.dimension();
        assert_eq!(dimension.width == 0, dimension.height == 0);
    }

    #[test]
    fn factories_resolve_on_linux() {
        assert!(
            crate::platform::file_system()
                .unwrap()
                .home_dir()
                .is_absolute()
        );
        assert!(crate::platform::network().is_ok() && crate::platform::terminal().is_ok());
    }
}
