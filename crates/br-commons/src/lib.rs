//! Biblioteca base (somente `std`), migrada de `br.commons`.
//!
//! Independente do DRACMA: reutilizável por outras aplicações. Módulos entram conforme
//! as tarefas do módulo `Core` no OpenBoard (projeto DRC).
//!
//! Diferenças de propósito em relação ao Java:
//!
//! - `br.commons.Result` é o [`std::result::Result`]; o que falta está em [`result::ResultExt`].
//! - Sem reflexão: `Meta`/`RT` não existem; a origem de uma chamada vem de [`meta::caller`] (`#[track_caller]`).
//! - Sem exceções: erros são valores ([`business::BusinessError`], erros de cada módulo).

pub mod business;
pub mod chrono;
pub mod crypto;
pub mod debug;
pub mod mapper;
pub mod math;
pub mod meta;
pub mod money;
pub mod parser;
pub mod platform;
pub mod result;
pub mod strings;
pub mod text;
pub mod threads;
pub mod tuple;

pub use mapper::Mapper;
pub use parser::Parser;
pub use result::ResultExt;
pub use tuple::Tuple;
