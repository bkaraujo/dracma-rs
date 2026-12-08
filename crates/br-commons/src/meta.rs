//! O que sobrou de `br.commons.Meta` sem reflexão: a origem de uma chamada e o nome do executável.

use std::fmt;
use std::panic::Location;

/// Ponto do código-fonte de onde veio uma chamada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StackFrame {
    /// Arquivo, relativo ao crate.
    pub file: &'static str,
    /// Linha.
    pub line: u32,
    /// Coluna.
    pub column: u32,
}

/// `at arquivo:linha`.
impl fmt::Display for StackFrame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "at {}:{}", self.file, self.line)
    }
}

/// Onde foi chamada a função que chama esta; propaga por funções marcadas com `#[track_caller]`.
#[track_caller]
pub fn caller() -> StackFrame {
    let location = Location::caller();
    StackFrame {
        file: location.file(),
        line: location.line(),
        column: location.column(),
    }
}

/// O nome do executável em execução, sem extensão; vazio se não puder ser lido.
pub fn main_name() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|path| {
            path.file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[track_caller]
    fn traced() -> StackFrame {
        caller()
    }

    #[test]
    fn the_frame_is_that_of_the_caller() {
        let line = line!() + 1;
        let frame = traced();
        assert!(frame.file.ends_with("meta.rs"));
        assert_eq!(frame.line, line);
        assert_eq!(frame.to_string(), format!("at {}:{line}", frame.file));
    }

    #[test]
    fn the_executable_has_a_name() {
        assert!(!main_name().is_empty());
    }
}
