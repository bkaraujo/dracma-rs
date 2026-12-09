//! Cores ANSI de 24 bits (`TerminalColor`).

use std::fmt;

/// Cores nomeadas do terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalColor {
    /// Zera as cores.
    Reset,
    /// Texto preto.
    Black,
    /// Texto vermelho.
    Red,
    /// Texto verde.
    Green,
    /// Texto amarelo.
    Yellow,
    /// Texto azul.
    Blue,
    /// Texto roxo.
    Purple,
    /// Texto ciano.
    Cyan,
    /// Texto branco.
    White,
    /// Texto preto brilhante.
    BlackBold,
    /// Texto vermelho brilhante.
    RedBold,
    /// Texto verde brilhante.
    GreenBold,
    /// Texto amarelo brilhante.
    YellowBold,
    /// Texto azul brilhante.
    BlueBold,
    /// Texto roxo brilhante.
    PurpleBold,
    /// Texto ciano brilhante.
    CyanBold,
    /// Texto branco brilhante.
    WhiteBold,
    /// Fundo preto.
    BlackBackground,
    /// Fundo vermelho.
    RedBackground,
    /// Fundo verde.
    GreenBackground,
    /// Fundo amarelo.
    YellowBackground,
    /// Fundo azul.
    BlueBackground,
    /// Fundo roxo.
    PurpleBackground,
    /// Fundo ciano.
    CyanBackground,
    /// Fundo branco.
    WhiteBackground,
}

/// Cor hexadecimal inválida: precisa de `#` e seis dígitos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidHex(pub String);

impl fmt::Display for InvalidHex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cor hexadecimal inválida (esperado #RRGGBB): {}", self.0)
    }
}

impl std::error::Error for InvalidHex {}

impl TerminalColor {
    /// Sequência de escape da cor.
    #[must_use]
    pub fn sequence(self) -> String {
        use TerminalColor::{
            Black, BlackBackground, BlackBold, Blue, BlueBackground, BlueBold, Cyan,
            CyanBackground, CyanBold, Green, GreenBackground, GreenBold, Purple, PurpleBackground,
            PurpleBold, Red, RedBackground, RedBold, Reset, White, WhiteBackground, WhiteBold,
            Yellow, YellowBackground, YellowBold,
        };
        let (background, (r, g, b)) = match self {
            Reset => return "\x1b[0m".to_string(),
            Black => (false, (0x00, 0x00, 0x00)),
            Red => (false, (0xC0, 0x00, 0x00)),
            Green => (false, (0x00, 0xFF, 0x00)),
            Yellow => (false, (0xC0, 0xC0, 0x00)),
            Blue => (false, (0x55, 0x55, 0xFF)),
            Purple => (false, (0xC0, 0x00, 0xC0)),
            Cyan => (false, (0x00, 0xC0, 0xC0)),
            White => (false, (0xC0, 0xC0, 0xC0)),
            BlackBold => (false, (0x80, 0x80, 0x80)),
            RedBold => (false, (0xF1, 0x4C, 0x4C)),
            GreenBold => (false, (0x25, 0xD9, 0x6B)),
            YellowBold => (false, (0xF4, 0xD0, 0x3F)),
            BlueBold => (false, (0x3B, 0x8E, 0xEA)),
            PurpleBold => (false, (0xFF, 0x00, 0xFF)),
            CyanBold => (false, (0x29, 0xB8, 0xDB)),
            WhiteBold => (false, (0xFF, 0xFF, 0xFF)),
            BlackBackground => (true, (0x00, 0x00, 0x00)),
            RedBackground => (true, (0xC0, 0x00, 0x00)),
            GreenBackground => (true, (0x00, 0xC0, 0x00)),
            YellowBackground => (true, (0xC0, 0xC0, 0x00)),
            BlueBackground => (true, (0x00, 0x00, 0xC0)),
            PurpleBackground => (true, (0xC0, 0x00, 0xC0)),
            CyanBackground => (true, (0x00, 0xC0, 0xC0)),
            WhiteBackground => (true, (0xC0, 0xC0, 0xC0)),
        };
        sequence(r, g, b, background)
    }

    /// `text` entre a cor e o [`Reset`](Self::Reset).
    #[must_use]
    pub fn colorize(self, text: &str) -> String {
        format!("{}{text}{}", self.sequence(), Self::Reset.sequence())
    }
}

impl fmt::Display for TerminalColor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.sequence())
    }
}

fn sequence(r: u8, g: u8, b: u8, background: bool) -> String {
    format!("\x1b[{};2;{r};{g};{b}m", if background { 48 } else { 38 })
}

/// Cor de texto RGB.
#[must_use]
pub fn of_rgb(r: u8, g: u8, b: u8) -> String {
    sequence(r, g, b, false)
}

/// Cor de texto a partir de `#RRGGBB`.
///
/// # Errors
/// [`InvalidHex`] sem `#` ou sem seis dígitos hexadecimais.
pub fn of_hex(hex: &str) -> Result<String, InvalidHex> {
    parse_hex(hex).map(|(r, g, b)| sequence(r, g, b, false))
}

/// Cor de fundo a partir de `#RRGGBB`.
///
/// # Errors
/// [`InvalidHex`] sem `#` ou sem seis dígitos hexadecimais.
pub fn of_hex_background(hex: &str) -> Result<String, InvalidHex> {
    parse_hex(hex).map(|(r, g, b)| sequence(r, g, b, true))
}

fn parse_hex(hex: &str) -> Result<(u8, u8, u8), InvalidHex> {
    let invalid = || InvalidHex(hex.to_string());
    let digits = hex
        .strip_prefix('#')
        .filter(|d| d.len() == 6 && d.is_ascii())
        .ok_or_else(invalid)?;
    let channel = |range: std::ops::Range<usize>| {
        u8::from_str_radix(&digits[range], 16).map_err(|_| invalid())
    };
    Ok((channel(0..2)?, channel(2..4)?, channel(4..6)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_colors_and_colorize() {
        assert_eq!(TerminalColor::Red.sequence(), "\x1b[38;2;192;0;0m");
        assert_eq!(
            TerminalColor::BlueBackground.sequence(),
            "\x1b[48;2;0;0;192m"
        );
        assert_eq!(
            TerminalColor::GreenBold.colorize("ok"),
            "\x1b[38;2;37;217;107mok\x1b[0m"
        );
    }

    #[test]
    fn hex_and_rgb() {
        assert_eq!(of_hex("#ff8800").unwrap(), of_rgb(255, 136, 0));
        assert_eq!(of_hex_background("#000001").unwrap(), "\x1b[48;2;0;0;1m");
        assert!(
            of_hex("ff8800").is_err() && of_hex("#ff88").is_err() && of_hex("#gg0000").is_err()
        );
    }
}
