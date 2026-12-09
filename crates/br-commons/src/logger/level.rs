//! Níveis de log (`br.commons.logger.LogLevel`).

/// Sequência ANSI que desliga a cor.
pub const RESET: &str = "\x1b[0m";
const PURPLE_BOLD: &str = "\x1b[1;35m";
const BLUE_BOLD: &str = "\x1b[1;34m";
const GREEN_BOLD: &str = "\x1b[1;32m";
const YELLOW_BOLD: &str = "\x1b[1;33m";
const RED_BOLD: &str = "\x1b[1;31m";

/// Nível de uma mensagem ou limite de um filtro; `Off` como limite silencia tudo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LogLevel {
    /// Silêncio total (só serve de limite).
    Off,
    /// Mais detalhado que `Trace`.
    Verbose,
    /// Rastreamento.
    Trace,
    /// Depuração.
    Debug,
    /// Informação.
    Info,
    /// Aviso.
    Warn,
    /// Erro.
    Error,
    /// Erro fatal.
    Fatal,
}

impl LogLevel {
    /// A sequência ANSI da cor do nível.
    pub fn color(self) -> &'static str {
        match self {
            Self::Off => RESET,
            Self::Verbose | Self::Trace => PURPLE_BOLD,
            Self::Debug => BLUE_BOLD,
            Self::Info => GREEN_BOLD,
            Self::Warn => YELLOW_BOLD,
            Self::Error | Self::Fatal => RED_BOLD,
        }
    }

    /// O nome do nível, com a largura fixa de 7 colunas (menos `Off`).
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "OFF",
            Self::Verbose => "VERBOSE",
            Self::Trace => "TRACE  ",
            Self::Debug => "DEBUG  ",
            Self::Info => "INFO   ",
            Self::Warn => "WARN   ",
            Self::Error => "ERROR  ",
            Self::Fatal => "FATAL  ",
        }
    }

    /// Cor seguida do nome: `\x1b[1;32mINFO   `.
    pub fn colored(self) -> String {
        format!("{}{}", self.color(), self.label())
    }

    /// O nível de nome `level` (qualquer caixa); `WARNING` é `Warn`, desconhecido é `Info`.
    pub fn from_name(level: &str) -> Self {
        match level.to_uppercase().as_str() {
            "OFF" => Self::Off,
            "VERBOSE" => Self::Verbose,
            "TRACE" => Self::Trace,
            "DEBUG" => Self::Debug,
            "WARN" | "WARNING" => Self::Warn,
            "ERROR" => Self::Error,
            "FATAL" => Self::Fatal,
            _ => Self::Info,
        }
    }

    /// Como [`LogLevel::from_name`], mas `None` para nome desconhecido (`INFO` é conhecido).
    pub fn parse(level: &str) -> Option<Self> {
        let known = [
            "OFF", "VERBOSE", "TRACE", "DEBUG", "INFO", "WARN", "WARNING", "ERROR", "FATAL",
        ];
        known
            .contains(&level.trim().to_uppercase().as_str())
            .then(|| Self::from_name(level.trim()))
    }

    /// Se uma mensagem deste nível passa por `threshold`; `Off` silencia tudo.
    pub fn reaches(self, threshold: LogLevel) -> bool {
        threshold != Self::Off && self >= threshold
    }
}

#[cfg(test)]
mod tests {
    use super::LogLevel::*;
    use super::*;

    #[test]
    fn from_name_is_case_insensitive() {
        assert_eq!(LogLevel::from_name("TRACE"), Trace);
        assert_eq!(LogLevel::from_name("trace"), Trace);
        assert_eq!(LogLevel::from_name("debug"), Debug);
        assert_eq!(LogLevel::from_name("WARNING"), Warn);
        assert_eq!(LogLevel::from_name("warn"), Warn);
        assert_eq!(LogLevel::from_name("error"), Error);
        assert_eq!(LogLevel::from_name("off"), Off);
    }

    #[test]
    fn unknown_defaults_to_info() {
        assert_eq!(LogLevel::from_name("INFO"), Info);
        assert_eq!(LogLevel::from_name("UNKNOWN"), Info);
        assert_eq!(LogLevel::from_name(""), Info);
        assert_eq!(LogLevel::parse("UNKNOWN"), None);
        assert_eq!(LogLevel::parse(" warn "), Some(Warn));
    }

    #[test]
    fn order_is_ascending_by_severity() {
        let ascending = [Verbose, Trace, Debug, Info, Warn, Error, Fatal];
        assert!(ascending.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(Off < Verbose);
    }

    #[test]
    fn colored_contains_the_name() {
        assert!(Info.colored().contains("INFO"));
        assert!(Error.colored().contains("ERROR"));
    }

    /// Regressão (H4): FATAL e VERBOSE caíam em INFO.
    #[test]
    fn from_name_maps_every_level() {
        assert_eq!(LogLevel::from_name("fatal"), Fatal);
        assert_eq!(LogLevel::from_name("VERBOSE"), Verbose);
    }

    #[test]
    fn off_threshold_silences_everything() {
        assert!(!Fatal.reaches(Off));
        assert!(Warn.reaches(Warn));
        assert!(!Debug.reaches(Info));
    }
}
