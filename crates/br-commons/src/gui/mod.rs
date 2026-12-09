//! Interface gráfica (`feature = "gtk"`): GTK 4 por FFI própria, sem crate de terceiros.
//!
//! Só a `libgtk-4` do sistema é necessária. O `unsafe` fica isolado em [`gtk`]; quem usa vê apenas tipos seguros.

#[cfg(feature = "gtk")]
pub mod gtk;
