//! Um provider por SO. Para acrescentar o Windows (DRC-8): módulo `windows` com `cfg(windows)` e um
//! ramo em cada `native_*`.

pub mod agnostic;
#[cfg(target_os = "linux")]
pub mod linux;

use super::{FileSystem, Network, Terminal};

#[cfg(target_os = "linux")]
pub(super) fn native_file_system() -> Option<Box<dyn FileSystem>> {
    Some(Box::new(linux::LinuxFileSystem))
}

#[cfg(target_os = "linux")]
pub(super) fn native_network() -> Option<Box<dyn Network>> {
    Some(Box::new(linux::LinuxNetwork))
}

#[cfg(target_os = "linux")]
pub(super) fn native_terminal() -> Option<Box<dyn Terminal>> {
    Some(Box::new(linux::LinuxTerminal))
}

#[cfg(not(target_os = "linux"))]
pub(super) fn native_file_system() -> Option<Box<dyn FileSystem>> {
    None
}

#[cfg(not(target_os = "linux"))]
pub(super) fn native_network() -> Option<Box<dyn Network>> {
    None
}

#[cfg(not(target_os = "linux"))]
pub(super) fn native_terminal() -> Option<Box<dyn Terminal>> {
    None
}
