//! Contrato de leitura de texto (`br.commons.Parser`).

/// Lê um `T` de um texto.
pub trait Parser<T> {
    /// O erro de um texto que não é um `T`.
    type Error;

    /// O `T` de `raw`.
    fn parse(&self, raw: &str) -> Result<T, Self::Error>;

    /// Se `raw` é um `T`.
    fn parseable(&self, raw: &str) -> bool {
        self.parse(raw).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::Parser;

    struct Digits;

    impl Parser<u32> for Digits {
        type Error = std::num::ParseIntError;

        fn parse(&self, raw: &str) -> Result<u32, Self::Error> {
            raw.parse()
        }
    }

    #[test]
    fn parseable_follows_parse() {
        assert!(Digits.parseable("12"));
        assert!(!Digits.parseable("x"));
        assert_eq!(Digits.parse("12"), Ok(12));
    }
}
