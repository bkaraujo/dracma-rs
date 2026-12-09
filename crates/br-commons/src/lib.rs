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

pub mod annotation;
pub mod business;
pub mod cache;
pub mod cdi;
pub mod chrono;
pub mod crypto;
pub mod debug;
pub mod font_awesome;
pub mod gui;
pub mod inflate;
pub mod lang;
pub mod locale;
pub mod logger;
pub mod mapper;
pub mod math;
pub mod message;
pub mod meta;
pub mod module;
pub mod money;
pub mod parser;
pub mod pdf;
pub mod persistence;
pub mod platform;
pub mod protocol;
pub mod result;
pub mod serializer;
pub mod sheet;
pub mod strings;
pub mod text;
pub mod threads;
pub mod tuple;
pub mod web;

pub use mapper::Mapper;
pub use parser::Parser;
pub use result::ResultExt;
pub use tuple::Tuple;

#[cfg(test)]
pub(crate) mod testing {
    use std::sync::{Mutex, MutexGuard, PoisonError};

    static LOCK: Mutex<()> = Mutex::new(());

    /// Serializa testes que mexem em estado global (logger, destino de `debug`).
    pub(crate) fn lock() -> MutexGuard<'static, ()> {
        LOCK.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
