//! Sistema operacional, arquivos, rede e terminal (`br.commons.platform`).
//!
//! Um serviço por SO, atrás de traits: [`FileSystem`], [`Network`] e [`Terminal`]. As fábricas
//! ([`file_system`], [`network`], [`terminal`]) escolhem o provider de [`Os::current`].
//!
//! - Linux: [`provider::linux`].
//! - Windows: pendente (decisão DRC-8); a costura é o `match` das fábricas e um módulo `provider::windows`
//!   com os mesmos traits.
//! - [`provider::agnostic`]: o que independe de SO (renderização ANSI, teste de porta por `bind`).
//!
//! `unsafe` fica isolado em `ffi`, o único módulo que declara `extern "C"`.
//! Fica de fora, por ora, o `NativeCache` (memória fora do heap), que não é parte de plataforma em Rust.

#![deny(unsafe_code)]

mod ffi;
mod files;
pub mod provider;
pub mod terminal_color;

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

pub use files::{copy, create, move_path};
pub use terminal_color::TerminalColor;

/// Sistema operacional em execução.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    /// Windows.
    Windows,
    /// Linux.
    Linux,
    /// macOS.
    Mac,
    /// Qualquer outro.
    Unknown,
}

impl Os {
    /// SO para o qual o crate foi compilado.
    #[must_use]
    pub const fn current() -> Self {
        if cfg!(target_os = "windows") {
            Self::Windows
        } else if cfg!(target_os = "linux") {
            Self::Linux
        } else if cfg!(target_os = "macos") {
            Self::Mac
        } else {
            Self::Unknown
        }
    }
}

/// Não há provider para o SO (`platformUnsupported`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnsupportedPlatform(pub Os);

impl fmt::Display for UnsupportedPlatform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "plataforma sem suporte: {:?}", self.0)
    }
}

impl std::error::Error for UnsupportedPlatform {}

/// Diretórios de referência do processo.
pub trait FileSystem {
    /// Diretório onde o processo foi iniciado (`jvmFS`); depende do diretório de trabalho.
    fn start_dir(&self) -> PathBuf;

    /// Diretório do usuário.
    fn home_dir(&self) -> PathBuf;
}

/// Inspeção de portas TCP locais.
pub trait Network {
    /// Se há um servidor escutando (LISTEN) na porta; estados transitórios (`TIME_WAIT`) não contam.
    ///
    /// Verificar e depois abrir a porta é uma corrida: em servidor, tente o `bind` e trate a falha.
    fn is_port_in_use(&self, port: u16) -> bool;
}

/// Tamanho do terminal em caracteres; `0 x 0` quando indisponível.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Dimension {
    /// Colunas.
    pub width: usize,
    /// Linhas.
    pub height: usize,
}

/// Terminal: tamanho e saída de células.
pub trait Terminal {
    /// Se a entrada e a saída padrão são um terminal.
    fn has_tty(&self) -> bool {
        use std::io::IsTerminal;
        io::stdin().is_terminal() && io::stdout().is_terminal()
    }

    /// Tamanho atual; `0 x 0` sem TTY.
    fn dimension(&self) -> Dimension;

    /// Escreve na saída padrão só as células `indices` de `buffer` (pontos de código, linha a linha).
    ///
    /// # Errors
    /// Falha de escrita na saída padrão.
    fn render(&self, buffer: &[u32], dimension: Dimension, indices: &[usize]) -> io::Result<()> {
        use std::io::Write;
        let bytes = provider::agnostic::render_cells(buffer, dimension, indices);
        let mut out = io::stdout().lock();
        out.write_all(&bytes)?;
        out.flush()
    }
}

/// Provider de [`FileSystem`] do SO atual.
///
/// # Errors
/// [`UnsupportedPlatform`] se não houver provider.
pub fn file_system() -> Result<Box<dyn FileSystem>, UnsupportedPlatform> {
    provider::native_file_system().ok_or(UnsupportedPlatform(Os::current()))
}

/// Provider de [`Network`] do SO atual.
///
/// # Errors
/// [`UnsupportedPlatform`] se não houver provider.
pub fn network() -> Result<Box<dyn Network>, UnsupportedPlatform> {
    provider::native_network().ok_or(UnsupportedPlatform(Os::current()))
}

/// Provider de [`Terminal`] do SO atual.
///
/// # Errors
/// [`UnsupportedPlatform`] se não houver provider.
pub fn terminal() -> Result<Box<dyn Terminal>, UnsupportedPlatform> {
    provider::native_terminal().ok_or(UnsupportedPlatform(Os::current()))
}

/// Resolve `target` dentro de si mesmo quando é um diretório (nome de `source`).
pub(crate) fn resolve_target(source: &Path, target: &Path) -> PathBuf {
    match source.file_name() {
        Some(name) if target.is_dir() => target.join(name),
        _ => target.to_path_buf(),
    }
}
