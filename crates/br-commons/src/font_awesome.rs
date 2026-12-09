//! Ícones do Font Awesome Free 7.3.1: um módulo por estilo ([`solid`], [`regular`], [`brands`]), uma
//! constante [`Icon`] por ícone, com o nome do Font Awesome e o ponto de código (glifo) nas fontes do pacote.
//!
//! A constante é o nome do Font Awesome em maiúsculas, `-` vira `_` (`solid::ARROW_RIGHT`: `fa-solid fa-arrow-right`);
//! o que começa com dígito ganha `_` antes (`solid::_0`, `brands::_500PX`). O glifo só aparece com a fonte do estilo
//! carregada (`Font Awesome 7 Free`: Solid, Regular; `Font Awesome 7 Brands`).
//!
//! Font Awesome Free 7.3.1 by @fontawesome - <https://fontawesome.com>
//! License - <https://fontawesome.com/license/free> (Icons: CC BY 4.0, Fonts: SIL OFL 1.1, Code: MIT License)
//! Copyright 2026 Fonticons, Inc.
//!
//! Gerado a partir de `css/fontawesome.css` e `svgs/` do pacote npm `@fortawesome/fontawesome-free` 7.3.1
//! (a mesma versão do dracma-web); para atualizar, gere de novo em vez de editar.

/// Estilo (família de fonte) de um ícone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Style {
    /// `fa-solid`.
    Solid,
    /// `fa-regular`.
    Regular,
    /// `fa-brands`.
    Brands,
}

impl Style {
    /// O nome do estilo na classe CSS: `solid`, `regular` ou `brands`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Solid => "solid",
            Self::Regular => "regular",
            Self::Brands => "brands",
        }
    }
}

/// Um ícone: estilo, nome do Font Awesome e glifo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Icon {
    style: Style,
    name: &'static str,
    glyph: char,
    text: &'static str,
}

impl Icon {
    const fn new(style: Style, name: &'static str, glyph: char, text: &'static str) -> Self {
        Self {
            style,
            name,
            glyph,
            text,
        }
    }

    /// O estilo do ícone.
    #[must_use]
    pub const fn style(&self) -> Style {
        self.style
    }

    /// O nome do Font Awesome: `house`, `arrow-right`, `500px` (a classe `fa-house`).
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// O glifo (ponto de código na área de uso privado) na fonte do estilo.
    #[must_use]
    pub const fn glyph(&self) -> char {
        self.glyph
    }

    /// O glifo como texto, para o rótulo de um botão ou de um widget (o mesmo que [`Icon::glyph`]).
    #[must_use]
    pub const fn text(&self) -> &'static str {
        self.text
    }

    /// As classes CSS: `fa-solid fa-house`.
    #[must_use]
    pub fn class(&self) -> String {
        format!("fa-{} fa-{}", self.style.name(), self.name)
    }
}

/// Os ícones `fa-solid`: 2001.
pub mod solid {
    use super::{Icon, Style};

    /// `fa-solid fa-0`.
    pub const _0: Icon = Icon::new(Style::Solid, "0", '\u{30}', "\u{30}");
    /// `fa-solid fa-1`.
    pub const _1: Icon = Icon::new(Style::Solid, "1", '\u{31}', "\u{31}");
    /// `fa-solid fa-2`.
    pub const _2: Icon = Icon::new(Style::Solid, "2", '\u{32}', "\u{32}");
    /// `fa-solid fa-3`.
    pub const _3: Icon = Icon::new(Style::Solid, "3", '\u{33}', "\u{33}");
    /// `fa-solid fa-4`.
    pub const _4: Icon = Icon::new(Style::Solid, "4", '\u{34}', "\u{34}");
    /// `fa-solid fa-5`.
    pub const _5: Icon = Icon::new(Style::Solid, "5", '\u{35}', "\u{35}");
    /// `fa-solid fa-6`.
    pub const _6: Icon = Icon::new(Style::Solid, "6", '\u{36}', "\u{36}");
    /// `fa-solid fa-7`.
    pub const _7: Icon = Icon::new(Style::Solid, "7", '\u{37}', "\u{37}");
    /// `fa-solid fa-8`.
    pub const _8: Icon = Icon::new(Style::Solid, "8", '\u{38}', "\u{38}");
    /// `fa-solid fa-9`.
    pub const _9: Icon = Icon::new(Style::Solid, "9", '\u{39}', "\u{39}");
    /// `fa-solid fa-a`.
    pub const A: Icon = Icon::new(Style::Solid, "a", '\u{41}', "\u{41}");
    /// `fa-solid fa-ad`.
    pub const AD: Icon = Icon::new(Style::Solid, "ad", '\u{f641}', "\u{f641}");
    /// `fa-solid fa-add`.
    pub const ADD: Icon = Icon::new(Style::Solid, "add", '\u{2b}', "\u{2b}");
    /// `fa-solid fa-address-book`.
    pub const ADDRESS_BOOK: Icon = Icon::new(Style::Solid, "address-book", '\u{f2b9}', "\u{f2b9}");
    /// `fa-solid fa-address-card`.
    pub const ADDRESS_CARD: Icon = Icon::new(Style::Solid, "address-card", '\u{f2bb}', "\u{f2bb}");
    /// `fa-solid fa-adjust`.
    pub const ADJUST: Icon = Icon::new(Style::Solid, "adjust", '\u{f042}', "\u{f042}");
    /// `fa-solid fa-air-freshener`.
    pub const AIR_FRESHENER: Icon =
        Icon::new(Style::Solid, "air-freshener", '\u{f5d0}', "\u{f5d0}");
    /// `fa-solid fa-alarm-clock`.
    pub const ALARM_CLOCK: Icon = Icon::new(Style::Solid, "alarm-clock", '\u{f34e}', "\u{f34e}");
    /// `fa-solid fa-align-center`.
    pub const ALIGN_CENTER: Icon = Icon::new(Style::Solid, "align-center", '\u{f037}', "\u{f037}");
    /// `fa-solid fa-align-justify`.
    pub const ALIGN_JUSTIFY: Icon =
        Icon::new(Style::Solid, "align-justify", '\u{f039}', "\u{f039}");
    /// `fa-solid fa-align-left`.
    pub const ALIGN_LEFT: Icon = Icon::new(Style::Solid, "align-left", '\u{f036}', "\u{f036}");
    /// `fa-solid fa-align-right`.
    pub const ALIGN_RIGHT: Icon = Icon::new(Style::Solid, "align-right", '\u{f038}', "\u{f038}");
    /// `fa-solid fa-allergies`.
    pub const ALLERGIES: Icon = Icon::new(Style::Solid, "allergies", '\u{f461}', "\u{f461}");
    /// `fa-solid fa-ambulance`.
    pub const AMBULANCE: Icon = Icon::new(Style::Solid, "ambulance", '\u{f0f9}', "\u{f0f9}");
    /// `fa-solid fa-american-sign-language-interpreting`.
    pub const AMERICAN_SIGN_LANGUAGE_INTERPRETING: Icon = Icon::new(
        Style::Solid,
        "american-sign-language-interpreting",
        '\u{f2a3}',
        "\u{f2a3}",
    );
    /// `fa-solid fa-anchor`.
    pub const ANCHOR: Icon = Icon::new(Style::Solid, "anchor", '\u{f13d}', "\u{f13d}");
    /// `fa-solid fa-anchor-circle-check`.
    pub const ANCHOR_CIRCLE_CHECK: Icon =
        Icon::new(Style::Solid, "anchor-circle-check", '\u{e4aa}', "\u{e4aa}");
    /// `fa-solid fa-anchor-circle-exclamation`.
    pub const ANCHOR_CIRCLE_EXCLAMATION: Icon = Icon::new(
        Style::Solid,
        "anchor-circle-exclamation",
        '\u{e4ab}',
        "\u{e4ab}",
    );
    /// `fa-solid fa-anchor-circle-xmark`.
    pub const ANCHOR_CIRCLE_XMARK: Icon =
        Icon::new(Style::Solid, "anchor-circle-xmark", '\u{e4ac}', "\u{e4ac}");
    /// `fa-solid fa-anchor-lock`.
    pub const ANCHOR_LOCK: Icon = Icon::new(Style::Solid, "anchor-lock", '\u{e4ad}', "\u{e4ad}");
    /// `fa-solid fa-angle-double-down`.
    pub const ANGLE_DOUBLE_DOWN: Icon =
        Icon::new(Style::Solid, "angle-double-down", '\u{f103}', "\u{f103}");
    /// `fa-solid fa-angle-double-left`.
    pub const ANGLE_DOUBLE_LEFT: Icon =
        Icon::new(Style::Solid, "angle-double-left", '\u{f100}', "\u{f100}");
    /// `fa-solid fa-angle-double-right`.
    pub const ANGLE_DOUBLE_RIGHT: Icon =
        Icon::new(Style::Solid, "angle-double-right", '\u{f101}', "\u{f101}");
    /// `fa-solid fa-angle-double-up`.
    pub const ANGLE_DOUBLE_UP: Icon =
        Icon::new(Style::Solid, "angle-double-up", '\u{f102}', "\u{f102}");
    /// `fa-solid fa-angle-down`.
    pub const ANGLE_DOWN: Icon = Icon::new(Style::Solid, "angle-down", '\u{f107}', "\u{f107}");
    /// `fa-solid fa-angle-left`.
    pub const ANGLE_LEFT: Icon = Icon::new(Style::Solid, "angle-left", '\u{f104}', "\u{f104}");
    /// `fa-solid fa-angle-right`.
    pub const ANGLE_RIGHT: Icon = Icon::new(Style::Solid, "angle-right", '\u{f105}', "\u{f105}");
    /// `fa-solid fa-angle-up`.
    pub const ANGLE_UP: Icon = Icon::new(Style::Solid, "angle-up", '\u{f106}', "\u{f106}");
    /// `fa-solid fa-angles-down`.
    pub const ANGLES_DOWN: Icon = Icon::new(Style::Solid, "angles-down", '\u{f103}', "\u{f103}");
    /// `fa-solid fa-angles-left`.
    pub const ANGLES_LEFT: Icon = Icon::new(Style::Solid, "angles-left", '\u{f100}', "\u{f100}");
    /// `fa-solid fa-angles-right`.
    pub const ANGLES_RIGHT: Icon = Icon::new(Style::Solid, "angles-right", '\u{f101}', "\u{f101}");
    /// `fa-solid fa-angles-up`.
    pub const ANGLES_UP: Icon = Icon::new(Style::Solid, "angles-up", '\u{f102}', "\u{f102}");
    /// `fa-solid fa-angry`.
    pub const ANGRY: Icon = Icon::new(Style::Solid, "angry", '\u{f556}', "\u{f556}");
    /// `fa-solid fa-ankh`.
    pub const ANKH: Icon = Icon::new(Style::Solid, "ankh", '\u{f644}', "\u{f644}");
    /// `fa-solid fa-apple-alt`.
    pub const APPLE_ALT: Icon = Icon::new(Style::Solid, "apple-alt", '\u{f5d1}', "\u{f5d1}");
    /// `fa-solid fa-apple-whole`.
    pub const APPLE_WHOLE: Icon = Icon::new(Style::Solid, "apple-whole", '\u{f5d1}', "\u{f5d1}");
    /// `fa-solid fa-aquarius`.
    pub const AQUARIUS: Icon = Icon::new(Style::Solid, "aquarius", '\u{e845}', "\u{e845}");
    /// `fa-solid fa-archive`.
    pub const ARCHIVE: Icon = Icon::new(Style::Solid, "archive", '\u{f187}', "\u{f187}");
    /// `fa-solid fa-archway`.
    pub const ARCHWAY: Icon = Icon::new(Style::Solid, "archway", '\u{f557}', "\u{f557}");
    /// `fa-solid fa-area-chart`.
    pub const AREA_CHART: Icon = Icon::new(Style::Solid, "area-chart", '\u{f1fe}', "\u{f1fe}");
    /// `fa-solid fa-aries`.
    pub const ARIES: Icon = Icon::new(Style::Solid, "aries", '\u{e846}', "\u{e846}");
    /// `fa-solid fa-arrow-alt-circle-down`.
    pub const ARROW_ALT_CIRCLE_DOWN: Icon = Icon::new(
        Style::Solid,
        "arrow-alt-circle-down",
        '\u{f358}',
        "\u{f358}",
    );
    /// `fa-solid fa-arrow-alt-circle-left`.
    pub const ARROW_ALT_CIRCLE_LEFT: Icon = Icon::new(
        Style::Solid,
        "arrow-alt-circle-left",
        '\u{f359}',
        "\u{f359}",
    );
    /// `fa-solid fa-arrow-alt-circle-right`.
    pub const ARROW_ALT_CIRCLE_RIGHT: Icon = Icon::new(
        Style::Solid,
        "arrow-alt-circle-right",
        '\u{f35a}',
        "\u{f35a}",
    );
    /// `fa-solid fa-arrow-alt-circle-up`.
    pub const ARROW_ALT_CIRCLE_UP: Icon =
        Icon::new(Style::Solid, "arrow-alt-circle-up", '\u{f35b}', "\u{f35b}");
    /// `fa-solid fa-arrow-circle-down`.
    pub const ARROW_CIRCLE_DOWN: Icon =
        Icon::new(Style::Solid, "arrow-circle-down", '\u{f0ab}', "\u{f0ab}");
    /// `fa-solid fa-arrow-circle-left`.
    pub const ARROW_CIRCLE_LEFT: Icon =
        Icon::new(Style::Solid, "arrow-circle-left", '\u{f0a8}', "\u{f0a8}");
    /// `fa-solid fa-arrow-circle-right`.
    pub const ARROW_CIRCLE_RIGHT: Icon =
        Icon::new(Style::Solid, "arrow-circle-right", '\u{f0a9}', "\u{f0a9}");
    /// `fa-solid fa-arrow-circle-up`.
    pub const ARROW_CIRCLE_UP: Icon =
        Icon::new(Style::Solid, "arrow-circle-up", '\u{f0aa}', "\u{f0aa}");
    /// `fa-solid fa-arrow-down`.
    pub const ARROW_DOWN: Icon = Icon::new(Style::Solid, "arrow-down", '\u{f063}', "\u{f063}");
    /// `fa-solid fa-arrow-down-1-9`.
    pub const ARROW_DOWN_1_9: Icon =
        Icon::new(Style::Solid, "arrow-down-1-9", '\u{f162}', "\u{f162}");
    /// `fa-solid fa-arrow-down-9-1`.
    pub const ARROW_DOWN_9_1: Icon =
        Icon::new(Style::Solid, "arrow-down-9-1", '\u{f886}', "\u{f886}");
    /// `fa-solid fa-arrow-down-a-z`.
    pub const ARROW_DOWN_A_Z: Icon =
        Icon::new(Style::Solid, "arrow-down-a-z", '\u{f15d}', "\u{f15d}");
    /// `fa-solid fa-arrow-down-long`.
    pub const ARROW_DOWN_LONG: Icon =
        Icon::new(Style::Solid, "arrow-down-long", '\u{f175}', "\u{f175}");
    /// `fa-solid fa-arrow-down-short-wide`.
    pub const ARROW_DOWN_SHORT_WIDE: Icon = Icon::new(
        Style::Solid,
        "arrow-down-short-wide",
        '\u{f884}',
        "\u{f884}",
    );
    /// `fa-solid fa-arrow-down-up-across-line`.
    pub const ARROW_DOWN_UP_ACROSS_LINE: Icon = Icon::new(
        Style::Solid,
        "arrow-down-up-across-line",
        '\u{e4af}',
        "\u{e4af}",
    );
    /// `fa-solid fa-arrow-down-up-lock`.
    pub const ARROW_DOWN_UP_LOCK: Icon =
        Icon::new(Style::Solid, "arrow-down-up-lock", '\u{e4b0}', "\u{e4b0}");
    /// `fa-solid fa-arrow-down-wide-short`.
    pub const ARROW_DOWN_WIDE_SHORT: Icon = Icon::new(
        Style::Solid,
        "arrow-down-wide-short",
        '\u{f160}',
        "\u{f160}",
    );
    /// `fa-solid fa-arrow-down-z-a`.
    pub const ARROW_DOWN_Z_A: Icon =
        Icon::new(Style::Solid, "arrow-down-z-a", '\u{f881}', "\u{f881}");
    /// `fa-solid fa-arrow-left`.
    pub const ARROW_LEFT: Icon = Icon::new(Style::Solid, "arrow-left", '\u{f060}', "\u{f060}");
    /// `fa-solid fa-arrow-left-long`.
    pub const ARROW_LEFT_LONG: Icon =
        Icon::new(Style::Solid, "arrow-left-long", '\u{f177}', "\u{f177}");
    /// `fa-solid fa-arrow-left-rotate`.
    pub const ARROW_LEFT_ROTATE: Icon =
        Icon::new(Style::Solid, "arrow-left-rotate", '\u{f0e2}', "\u{f0e2}");
    /// `fa-solid fa-arrow-pointer`.
    pub const ARROW_POINTER: Icon =
        Icon::new(Style::Solid, "arrow-pointer", '\u{f245}', "\u{f245}");
    /// `fa-solid fa-arrow-right`.
    pub const ARROW_RIGHT: Icon = Icon::new(Style::Solid, "arrow-right", '\u{f061}', "\u{f061}");
    /// `fa-solid fa-arrow-right-arrow-left`.
    pub const ARROW_RIGHT_ARROW_LEFT: Icon = Icon::new(
        Style::Solid,
        "arrow-right-arrow-left",
        '\u{f0ec}',
        "\u{f0ec}",
    );
    /// `fa-solid fa-arrow-right-from-bracket`.
    pub const ARROW_RIGHT_FROM_BRACKET: Icon = Icon::new(
        Style::Solid,
        "arrow-right-from-bracket",
        '\u{f08b}',
        "\u{f08b}",
    );
    /// `fa-solid fa-arrow-right-from-file`.
    pub const ARROW_RIGHT_FROM_FILE: Icon = Icon::new(
        Style::Solid,
        "arrow-right-from-file",
        '\u{f56e}',
        "\u{f56e}",
    );
    /// `fa-solid fa-arrow-right-long`.
    pub const ARROW_RIGHT_LONG: Icon =
        Icon::new(Style::Solid, "arrow-right-long", '\u{f178}', "\u{f178}");
    /// `fa-solid fa-arrow-right-rotate`.
    pub const ARROW_RIGHT_ROTATE: Icon =
        Icon::new(Style::Solid, "arrow-right-rotate", '\u{f01e}', "\u{f01e}");
    /// `fa-solid fa-arrow-right-to-bracket`.
    pub const ARROW_RIGHT_TO_BRACKET: Icon = Icon::new(
        Style::Solid,
        "arrow-right-to-bracket",
        '\u{f090}',
        "\u{f090}",
    );
    /// `fa-solid fa-arrow-right-to-city`.
    pub const ARROW_RIGHT_TO_CITY: Icon =
        Icon::new(Style::Solid, "arrow-right-to-city", '\u{e4b3}', "\u{e4b3}");
    /// `fa-solid fa-arrow-right-to-file`.
    pub const ARROW_RIGHT_TO_FILE: Icon =
        Icon::new(Style::Solid, "arrow-right-to-file", '\u{f56f}', "\u{f56f}");
    /// `fa-solid fa-arrow-rotate-back`.
    pub const ARROW_ROTATE_BACK: Icon =
        Icon::new(Style::Solid, "arrow-rotate-back", '\u{f0e2}', "\u{f0e2}");
    /// `fa-solid fa-arrow-rotate-backward`.
    pub const ARROW_ROTATE_BACKWARD: Icon = Icon::new(
        Style::Solid,
        "arrow-rotate-backward",
        '\u{f0e2}',
        "\u{f0e2}",
    );
    /// `fa-solid fa-arrow-rotate-forward`.
    pub const ARROW_ROTATE_FORWARD: Icon =
        Icon::new(Style::Solid, "arrow-rotate-forward", '\u{f01e}', "\u{f01e}");
    /// `fa-solid fa-arrow-rotate-left`.
    pub const ARROW_ROTATE_LEFT: Icon =
        Icon::new(Style::Solid, "arrow-rotate-left", '\u{f0e2}', "\u{f0e2}");
    /// `fa-solid fa-arrow-rotate-right`.
    pub const ARROW_ROTATE_RIGHT: Icon =
        Icon::new(Style::Solid, "arrow-rotate-right", '\u{f01e}', "\u{f01e}");
    /// `fa-solid fa-arrow-trend-down`.
    pub const ARROW_TREND_DOWN: Icon =
        Icon::new(Style::Solid, "arrow-trend-down", '\u{e097}', "\u{e097}");
    /// `fa-solid fa-arrow-trend-up`.
    pub const ARROW_TREND_UP: Icon =
        Icon::new(Style::Solid, "arrow-trend-up", '\u{e098}', "\u{e098}");
    /// `fa-solid fa-arrow-turn-down`.
    pub const ARROW_TURN_DOWN: Icon =
        Icon::new(Style::Solid, "arrow-turn-down", '\u{f149}', "\u{f149}");
    /// `fa-solid fa-arrow-turn-up`.
    pub const ARROW_TURN_UP: Icon =
        Icon::new(Style::Solid, "arrow-turn-up", '\u{f148}', "\u{f148}");
    /// `fa-solid fa-arrow-up`.
    pub const ARROW_UP: Icon = Icon::new(Style::Solid, "arrow-up", '\u{f062}', "\u{f062}");
    /// `fa-solid fa-arrow-up-1-9`.
    pub const ARROW_UP_1_9: Icon = Icon::new(Style::Solid, "arrow-up-1-9", '\u{f163}', "\u{f163}");
    /// `fa-solid fa-arrow-up-9-1`.
    pub const ARROW_UP_9_1: Icon = Icon::new(Style::Solid, "arrow-up-9-1", '\u{f887}', "\u{f887}");
    /// `fa-solid fa-arrow-up-a-z`.
    pub const ARROW_UP_A_Z: Icon = Icon::new(Style::Solid, "arrow-up-a-z", '\u{f15e}', "\u{f15e}");
    /// `fa-solid fa-arrow-up-from-bracket`.
    pub const ARROW_UP_FROM_BRACKET: Icon = Icon::new(
        Style::Solid,
        "arrow-up-from-bracket",
        '\u{e09a}',
        "\u{e09a}",
    );
    /// `fa-solid fa-arrow-up-from-ground-water`.
    pub const ARROW_UP_FROM_GROUND_WATER: Icon = Icon::new(
        Style::Solid,
        "arrow-up-from-ground-water",
        '\u{e4b5}',
        "\u{e4b5}",
    );
    /// `fa-solid fa-arrow-up-from-water-pump`.
    pub const ARROW_UP_FROM_WATER_PUMP: Icon = Icon::new(
        Style::Solid,
        "arrow-up-from-water-pump",
        '\u{e4b6}',
        "\u{e4b6}",
    );
    /// `fa-solid fa-arrow-up-long`.
    pub const ARROW_UP_LONG: Icon =
        Icon::new(Style::Solid, "arrow-up-long", '\u{f176}', "\u{f176}");
    /// `fa-solid fa-arrow-up-right-dots`.
    pub const ARROW_UP_RIGHT_DOTS: Icon =
        Icon::new(Style::Solid, "arrow-up-right-dots", '\u{e4b7}', "\u{e4b7}");
    /// `fa-solid fa-arrow-up-right-from-square`.
    pub const ARROW_UP_RIGHT_FROM_SQUARE: Icon = Icon::new(
        Style::Solid,
        "arrow-up-right-from-square",
        '\u{f08e}',
        "\u{f08e}",
    );
    /// `fa-solid fa-arrow-up-short-wide`.
    pub const ARROW_UP_SHORT_WIDE: Icon =
        Icon::new(Style::Solid, "arrow-up-short-wide", '\u{f885}', "\u{f885}");
    /// `fa-solid fa-arrow-up-wide-short`.
    pub const ARROW_UP_WIDE_SHORT: Icon =
        Icon::new(Style::Solid, "arrow-up-wide-short", '\u{f161}', "\u{f161}");
    /// `fa-solid fa-arrow-up-z-a`.
    pub const ARROW_UP_Z_A: Icon = Icon::new(Style::Solid, "arrow-up-z-a", '\u{f882}', "\u{f882}");
    /// `fa-solid fa-arrows`.
    pub const ARROWS: Icon = Icon::new(Style::Solid, "arrows", '\u{f047}', "\u{f047}");
    /// `fa-solid fa-arrows-alt`.
    pub const ARROWS_ALT: Icon = Icon::new(Style::Solid, "arrows-alt", '\u{f0b2}', "\u{f0b2}");
    /// `fa-solid fa-arrows-alt-h`.
    pub const ARROWS_ALT_H: Icon = Icon::new(Style::Solid, "arrows-alt-h", '\u{f337}', "\u{f337}");
    /// `fa-solid fa-arrows-alt-v`.
    pub const ARROWS_ALT_V: Icon = Icon::new(Style::Solid, "arrows-alt-v", '\u{f338}', "\u{f338}");
    /// `fa-solid fa-arrows-down-to-line`.
    pub const ARROWS_DOWN_TO_LINE: Icon =
        Icon::new(Style::Solid, "arrows-down-to-line", '\u{e4b8}', "\u{e4b8}");
    /// `fa-solid fa-arrows-down-to-people`.
    pub const ARROWS_DOWN_TO_PEOPLE: Icon = Icon::new(
        Style::Solid,
        "arrows-down-to-people",
        '\u{e4b9}',
        "\u{e4b9}",
    );
    /// `fa-solid fa-arrows-h`.
    pub const ARROWS_H: Icon = Icon::new(Style::Solid, "arrows-h", '\u{f07e}', "\u{f07e}");
    /// `fa-solid fa-arrows-left-right`.
    pub const ARROWS_LEFT_RIGHT: Icon =
        Icon::new(Style::Solid, "arrows-left-right", '\u{f07e}', "\u{f07e}");
    /// `fa-solid fa-arrows-left-right-to-line`.
    pub const ARROWS_LEFT_RIGHT_TO_LINE: Icon = Icon::new(
        Style::Solid,
        "arrows-left-right-to-line",
        '\u{e4ba}',
        "\u{e4ba}",
    );
    /// `fa-solid fa-arrows-rotate`.
    pub const ARROWS_ROTATE: Icon =
        Icon::new(Style::Solid, "arrows-rotate", '\u{f021}', "\u{f021}");
    /// `fa-solid fa-arrows-spin`.
    pub const ARROWS_SPIN: Icon = Icon::new(Style::Solid, "arrows-spin", '\u{e4bb}', "\u{e4bb}");
    /// `fa-solid fa-arrows-split-up-and-left`.
    pub const ARROWS_SPLIT_UP_AND_LEFT: Icon = Icon::new(
        Style::Solid,
        "arrows-split-up-and-left",
        '\u{e4bc}',
        "\u{e4bc}",
    );
    /// `fa-solid fa-arrows-to-circle`.
    pub const ARROWS_TO_CIRCLE: Icon =
        Icon::new(Style::Solid, "arrows-to-circle", '\u{e4bd}', "\u{e4bd}");
    /// `fa-solid fa-arrows-to-dot`.
    pub const ARROWS_TO_DOT: Icon =
        Icon::new(Style::Solid, "arrows-to-dot", '\u{e4be}', "\u{e4be}");
    /// `fa-solid fa-arrows-to-eye`.
    pub const ARROWS_TO_EYE: Icon =
        Icon::new(Style::Solid, "arrows-to-eye", '\u{e4bf}', "\u{e4bf}");
    /// `fa-solid fa-arrows-turn-right`.
    pub const ARROWS_TURN_RIGHT: Icon =
        Icon::new(Style::Solid, "arrows-turn-right", '\u{e4c0}', "\u{e4c0}");
    /// `fa-solid fa-arrows-turn-to-dots`.
    pub const ARROWS_TURN_TO_DOTS: Icon =
        Icon::new(Style::Solid, "arrows-turn-to-dots", '\u{e4c1}', "\u{e4c1}");
    /// `fa-solid fa-arrows-up-down`.
    pub const ARROWS_UP_DOWN: Icon =
        Icon::new(Style::Solid, "arrows-up-down", '\u{f07d}', "\u{f07d}");
    /// `fa-solid fa-arrows-up-down-left-right`.
    pub const ARROWS_UP_DOWN_LEFT_RIGHT: Icon = Icon::new(
        Style::Solid,
        "arrows-up-down-left-right",
        '\u{f047}',
        "\u{f047}",
    );
    /// `fa-solid fa-arrows-up-to-line`.
    pub const ARROWS_UP_TO_LINE: Icon =
        Icon::new(Style::Solid, "arrows-up-to-line", '\u{e4c2}', "\u{e4c2}");
    /// `fa-solid fa-arrows-v`.
    pub const ARROWS_V: Icon = Icon::new(Style::Solid, "arrows-v", '\u{f07d}', "\u{f07d}");
    /// `fa-solid fa-asl-interpreting`.
    pub const ASL_INTERPRETING: Icon =
        Icon::new(Style::Solid, "asl-interpreting", '\u{f2a3}', "\u{f2a3}");
    /// `fa-solid fa-assistive-listening-systems`.
    pub const ASSISTIVE_LISTENING_SYSTEMS: Icon = Icon::new(
        Style::Solid,
        "assistive-listening-systems",
        '\u{f2a2}',
        "\u{f2a2}",
    );
    /// `fa-solid fa-asterisk`.
    pub const ASTERISK: Icon = Icon::new(Style::Solid, "asterisk", '\u{2a}', "\u{2a}");
    /// `fa-solid fa-at`.
    pub const AT: Icon = Icon::new(Style::Solid, "at", '\u{40}', "\u{40}");
    /// `fa-solid fa-atlas`.
    pub const ATLAS: Icon = Icon::new(Style::Solid, "atlas", '\u{f558}', "\u{f558}");
    /// `fa-solid fa-atom`.
    pub const ATOM: Icon = Icon::new(Style::Solid, "atom", '\u{f5d2}', "\u{f5d2}");
    /// `fa-solid fa-audio-description`.
    pub const AUDIO_DESCRIPTION: Icon =
        Icon::new(Style::Solid, "audio-description", '\u{f29e}', "\u{f29e}");
    /// `fa-solid fa-austral-sign`.
    pub const AUSTRAL_SIGN: Icon = Icon::new(Style::Solid, "austral-sign", '\u{e0a9}', "\u{e0a9}");
    /// `fa-solid fa-automobile`.
    pub const AUTOMOBILE: Icon = Icon::new(Style::Solid, "automobile", '\u{f1b9}', "\u{f1b9}");
    /// `fa-solid fa-award`.
    pub const AWARD: Icon = Icon::new(Style::Solid, "award", '\u{f559}', "\u{f559}");
    /// `fa-solid fa-b`.
    pub const B: Icon = Icon::new(Style::Solid, "b", '\u{42}', "\u{42}");
    /// `fa-solid fa-baby`.
    pub const BABY: Icon = Icon::new(Style::Solid, "baby", '\u{f77c}', "\u{f77c}");
    /// `fa-solid fa-baby-carriage`.
    pub const BABY_CARRIAGE: Icon =
        Icon::new(Style::Solid, "baby-carriage", '\u{f77d}', "\u{f77d}");
    /// `fa-solid fa-backspace`.
    pub const BACKSPACE: Icon = Icon::new(Style::Solid, "backspace", '\u{f55a}', "\u{f55a}");
    /// `fa-solid fa-backward`.
    pub const BACKWARD: Icon = Icon::new(Style::Solid, "backward", '\u{f04a}', "\u{f04a}");
    /// `fa-solid fa-backward-fast`.
    pub const BACKWARD_FAST: Icon =
        Icon::new(Style::Solid, "backward-fast", '\u{f049}', "\u{f049}");
    /// `fa-solid fa-backward-step`.
    pub const BACKWARD_STEP: Icon =
        Icon::new(Style::Solid, "backward-step", '\u{f048}', "\u{f048}");
    /// `fa-solid fa-bacon`.
    pub const BACON: Icon = Icon::new(Style::Solid, "bacon", '\u{f7e5}', "\u{f7e5}");
    /// `fa-solid fa-bacteria`.
    pub const BACTERIA: Icon = Icon::new(Style::Solid, "bacteria", '\u{e059}', "\u{e059}");
    /// `fa-solid fa-bacterium`.
    pub const BACTERIUM: Icon = Icon::new(Style::Solid, "bacterium", '\u{e05a}', "\u{e05a}");
    /// `fa-solid fa-bag-shopping`.
    pub const BAG_SHOPPING: Icon = Icon::new(Style::Solid, "bag-shopping", '\u{f290}', "\u{f290}");
    /// `fa-solid fa-bahai`.
    pub const BAHAI: Icon = Icon::new(Style::Solid, "bahai", '\u{f666}', "\u{f666}");
    /// `fa-solid fa-baht-sign`.
    pub const BAHT_SIGN: Icon = Icon::new(Style::Solid, "baht-sign", '\u{e0ac}', "\u{e0ac}");
    /// `fa-solid fa-balance-scale`.
    pub const BALANCE_SCALE: Icon =
        Icon::new(Style::Solid, "balance-scale", '\u{f24e}', "\u{f24e}");
    /// `fa-solid fa-balance-scale-left`.
    pub const BALANCE_SCALE_LEFT: Icon =
        Icon::new(Style::Solid, "balance-scale-left", '\u{f515}', "\u{f515}");
    /// `fa-solid fa-balance-scale-right`.
    pub const BALANCE_SCALE_RIGHT: Icon =
        Icon::new(Style::Solid, "balance-scale-right", '\u{f516}', "\u{f516}");
    /// `fa-solid fa-ban`.
    pub const BAN: Icon = Icon::new(Style::Solid, "ban", '\u{f05e}', "\u{f05e}");
    /// `fa-solid fa-ban-smoking`.
    pub const BAN_SMOKING: Icon = Icon::new(Style::Solid, "ban-smoking", '\u{f54d}', "\u{f54d}");
    /// `fa-solid fa-band-aid`.
    pub const BAND_AID: Icon = Icon::new(Style::Solid, "band-aid", '\u{f462}', "\u{f462}");
    /// `fa-solid fa-bandage`.
    pub const BANDAGE: Icon = Icon::new(Style::Solid, "bandage", '\u{f462}', "\u{f462}");
    /// `fa-solid fa-bangladeshi-taka-sign`.
    pub const BANGLADESHI_TAKA_SIGN: Icon = Icon::new(
        Style::Solid,
        "bangladeshi-taka-sign",
        '\u{e2e6}',
        "\u{e2e6}",
    );
    /// `fa-solid fa-bank`.
    pub const BANK: Icon = Icon::new(Style::Solid, "bank", '\u{f19c}', "\u{f19c}");
    /// `fa-solid fa-bar-chart`.
    pub const BAR_CHART: Icon = Icon::new(Style::Solid, "bar-chart", '\u{f080}', "\u{f080}");
    /// `fa-solid fa-barcode`.
    pub const BARCODE: Icon = Icon::new(Style::Solid, "barcode", '\u{f02a}', "\u{f02a}");
    /// `fa-solid fa-bars`.
    pub const BARS: Icon = Icon::new(Style::Solid, "bars", '\u{f0c9}', "\u{f0c9}");
    /// `fa-solid fa-bars-progress`.
    pub const BARS_PROGRESS: Icon =
        Icon::new(Style::Solid, "bars-progress", '\u{f828}', "\u{f828}");
    /// `fa-solid fa-bars-staggered`.
    pub const BARS_STAGGERED: Icon =
        Icon::new(Style::Solid, "bars-staggered", '\u{f550}', "\u{f550}");
    /// `fa-solid fa-baseball`.
    pub const BASEBALL: Icon = Icon::new(Style::Solid, "baseball", '\u{f433}', "\u{f433}");
    /// `fa-solid fa-baseball-ball`.
    pub const BASEBALL_BALL: Icon =
        Icon::new(Style::Solid, "baseball-ball", '\u{f433}', "\u{f433}");
    /// `fa-solid fa-baseball-bat-ball`.
    pub const BASEBALL_BAT_BALL: Icon =
        Icon::new(Style::Solid, "baseball-bat-ball", '\u{f432}', "\u{f432}");
    /// `fa-solid fa-basket-shopping`.
    pub const BASKET_SHOPPING: Icon =
        Icon::new(Style::Solid, "basket-shopping", '\u{f291}', "\u{f291}");
    /// `fa-solid fa-basketball`.
    pub const BASKETBALL: Icon = Icon::new(Style::Solid, "basketball", '\u{f434}', "\u{f434}");
    /// `fa-solid fa-basketball-ball`.
    pub const BASKETBALL_BALL: Icon =
        Icon::new(Style::Solid, "basketball-ball", '\u{f434}', "\u{f434}");
    /// `fa-solid fa-bath`.
    pub const BATH: Icon = Icon::new(Style::Solid, "bath", '\u{f2cd}', "\u{f2cd}");
    /// `fa-solid fa-bathtub`.
    pub const BATHTUB: Icon = Icon::new(Style::Solid, "bathtub", '\u{f2cd}', "\u{f2cd}");
    /// `fa-solid fa-battery`.
    pub const BATTERY: Icon = Icon::new(Style::Solid, "battery", '\u{f240}', "\u{f240}");
    /// `fa-solid fa-battery-0`.
    pub const BATTERY_0: Icon = Icon::new(Style::Solid, "battery-0", '\u{f244}', "\u{f244}");
    /// `fa-solid fa-battery-2`.
    pub const BATTERY_2: Icon = Icon::new(Style::Solid, "battery-2", '\u{f243}', "\u{f243}");
    /// `fa-solid fa-battery-3`.
    pub const BATTERY_3: Icon = Icon::new(Style::Solid, "battery-3", '\u{f242}', "\u{f242}");
    /// `fa-solid fa-battery-4`.
    pub const BATTERY_4: Icon = Icon::new(Style::Solid, "battery-4", '\u{f241}', "\u{f241}");
    /// `fa-solid fa-battery-5`.
    pub const BATTERY_5: Icon = Icon::new(Style::Solid, "battery-5", '\u{f240}', "\u{f240}");
    /// `fa-solid fa-battery-car`.
    pub const BATTERY_CAR: Icon = Icon::new(Style::Solid, "battery-car", '\u{f5df}', "\u{f5df}");
    /// `fa-solid fa-battery-empty`.
    pub const BATTERY_EMPTY: Icon =
        Icon::new(Style::Solid, "battery-empty", '\u{f244}', "\u{f244}");
    /// `fa-solid fa-battery-full`.
    pub const BATTERY_FULL: Icon = Icon::new(Style::Solid, "battery-full", '\u{f240}', "\u{f240}");
    /// `fa-solid fa-battery-half`.
    pub const BATTERY_HALF: Icon = Icon::new(Style::Solid, "battery-half", '\u{f242}', "\u{f242}");
    /// `fa-solid fa-battery-quarter`.
    pub const BATTERY_QUARTER: Icon =
        Icon::new(Style::Solid, "battery-quarter", '\u{f243}', "\u{f243}");
    /// `fa-solid fa-battery-three-quarters`.
    pub const BATTERY_THREE_QUARTERS: Icon = Icon::new(
        Style::Solid,
        "battery-three-quarters",
        '\u{f241}',
        "\u{f241}",
    );
    /// `fa-solid fa-bed`.
    pub const BED: Icon = Icon::new(Style::Solid, "bed", '\u{f236}', "\u{f236}");
    /// `fa-solid fa-bed-pulse`.
    pub const BED_PULSE: Icon = Icon::new(Style::Solid, "bed-pulse", '\u{f487}', "\u{f487}");
    /// `fa-solid fa-beer`.
    pub const BEER: Icon = Icon::new(Style::Solid, "beer", '\u{f0fc}', "\u{f0fc}");
    /// `fa-solid fa-beer-mug-empty`.
    pub const BEER_MUG_EMPTY: Icon =
        Icon::new(Style::Solid, "beer-mug-empty", '\u{f0fc}', "\u{f0fc}");
    /// `fa-solid fa-bell`.
    pub const BELL: Icon = Icon::new(Style::Solid, "bell", '\u{f0f3}', "\u{f0f3}");
    /// `fa-solid fa-bell-concierge`.
    pub const BELL_CONCIERGE: Icon =
        Icon::new(Style::Solid, "bell-concierge", '\u{f562}', "\u{f562}");
    /// `fa-solid fa-bell-slash`.
    pub const BELL_SLASH: Icon = Icon::new(Style::Solid, "bell-slash", '\u{f1f6}', "\u{f1f6}");
    /// `fa-solid fa-bezier-curve`.
    pub const BEZIER_CURVE: Icon = Icon::new(Style::Solid, "bezier-curve", '\u{f55b}', "\u{f55b}");
    /// `fa-solid fa-bible`.
    pub const BIBLE: Icon = Icon::new(Style::Solid, "bible", '\u{f647}', "\u{f647}");
    /// `fa-solid fa-bicycle`.
    pub const BICYCLE: Icon = Icon::new(Style::Solid, "bicycle", '\u{f206}', "\u{f206}");
    /// `fa-solid fa-biking`.
    pub const BIKING: Icon = Icon::new(Style::Solid, "biking", '\u{f84a}', "\u{f84a}");
    /// `fa-solid fa-binoculars`.
    pub const BINOCULARS: Icon = Icon::new(Style::Solid, "binoculars", '\u{f1e5}', "\u{f1e5}");
    /// `fa-solid fa-biohazard`.
    pub const BIOHAZARD: Icon = Icon::new(Style::Solid, "biohazard", '\u{f780}', "\u{f780}");
    /// `fa-solid fa-birthday-cake`.
    pub const BIRTHDAY_CAKE: Icon =
        Icon::new(Style::Solid, "birthday-cake", '\u{f1fd}', "\u{f1fd}");
    /// `fa-solid fa-bitcoin-sign`.
    pub const BITCOIN_SIGN: Icon = Icon::new(Style::Solid, "bitcoin-sign", '\u{e0b4}', "\u{e0b4}");
    /// `fa-solid fa-blackboard`.
    pub const BLACKBOARD: Icon = Icon::new(Style::Solid, "blackboard", '\u{f51b}', "\u{f51b}");
    /// `fa-solid fa-blender`.
    pub const BLENDER: Icon = Icon::new(Style::Solid, "blender", '\u{f517}', "\u{f517}");
    /// `fa-solid fa-blender-phone`.
    pub const BLENDER_PHONE: Icon =
        Icon::new(Style::Solid, "blender-phone", '\u{f6b6}', "\u{f6b6}");
    /// `fa-solid fa-blind`.
    pub const BLIND: Icon = Icon::new(Style::Solid, "blind", '\u{f29d}', "\u{f29d}");
    /// `fa-solid fa-blog`.
    pub const BLOG: Icon = Icon::new(Style::Solid, "blog", '\u{f781}', "\u{f781}");
    /// `fa-solid fa-bold`.
    pub const BOLD: Icon = Icon::new(Style::Solid, "bold", '\u{f032}', "\u{f032}");
    /// `fa-solid fa-bolt`.
    pub const BOLT: Icon = Icon::new(Style::Solid, "bolt", '\u{f0e7}', "\u{f0e7}");
    /// `fa-solid fa-bolt-lightning`.
    pub const BOLT_LIGHTNING: Icon =
        Icon::new(Style::Solid, "bolt-lightning", '\u{e0b7}', "\u{e0b7}");
    /// `fa-solid fa-bomb`.
    pub const BOMB: Icon = Icon::new(Style::Solid, "bomb", '\u{f1e2}', "\u{f1e2}");
    /// `fa-solid fa-bone`.
    pub const BONE: Icon = Icon::new(Style::Solid, "bone", '\u{f5d7}', "\u{f5d7}");
    /// `fa-solid fa-bong`.
    pub const BONG: Icon = Icon::new(Style::Solid, "bong", '\u{f55c}', "\u{f55c}");
    /// `fa-solid fa-book`.
    pub const BOOK: Icon = Icon::new(Style::Solid, "book", '\u{f02d}', "\u{f02d}");
    /// `fa-solid fa-book-atlas`.
    pub const BOOK_ATLAS: Icon = Icon::new(Style::Solid, "book-atlas", '\u{f558}', "\u{f558}");
    /// `fa-solid fa-book-bible`.
    pub const BOOK_BIBLE: Icon = Icon::new(Style::Solid, "book-bible", '\u{f647}', "\u{f647}");
    /// `fa-solid fa-book-bookmark`.
    pub const BOOK_BOOKMARK: Icon =
        Icon::new(Style::Solid, "book-bookmark", '\u{e0bb}', "\u{e0bb}");
    /// `fa-solid fa-book-dead`.
    pub const BOOK_DEAD: Icon = Icon::new(Style::Solid, "book-dead", '\u{f6b7}', "\u{f6b7}");
    /// `fa-solid fa-book-journal-whills`.
    pub const BOOK_JOURNAL_WHILLS: Icon =
        Icon::new(Style::Solid, "book-journal-whills", '\u{f66a}', "\u{f66a}");
    /// `fa-solid fa-book-medical`.
    pub const BOOK_MEDICAL: Icon = Icon::new(Style::Solid, "book-medical", '\u{f7e6}', "\u{f7e6}");
    /// `fa-solid fa-book-open`.
    pub const BOOK_OPEN: Icon = Icon::new(Style::Solid, "book-open", '\u{f518}', "\u{f518}");
    /// `fa-solid fa-book-open-reader`.
    pub const BOOK_OPEN_READER: Icon =
        Icon::new(Style::Solid, "book-open-reader", '\u{f5da}', "\u{f5da}");
    /// `fa-solid fa-book-quran`.
    pub const BOOK_QURAN: Icon = Icon::new(Style::Solid, "book-quran", '\u{f687}', "\u{f687}");
    /// `fa-solid fa-book-reader`.
    pub const BOOK_READER: Icon = Icon::new(Style::Solid, "book-reader", '\u{f5da}', "\u{f5da}");
    /// `fa-solid fa-book-skull`.
    pub const BOOK_SKULL: Icon = Icon::new(Style::Solid, "book-skull", '\u{f6b7}', "\u{f6b7}");
    /// `fa-solid fa-book-tanakh`.
    pub const BOOK_TANAKH: Icon = Icon::new(Style::Solid, "book-tanakh", '\u{f827}', "\u{f827}");
    /// `fa-solid fa-bookmark`.
    pub const BOOKMARK: Icon = Icon::new(Style::Solid, "bookmark", '\u{f02e}', "\u{f02e}");
    /// `fa-solid fa-border-all`.
    pub const BORDER_ALL: Icon = Icon::new(Style::Solid, "border-all", '\u{f84c}', "\u{f84c}");
    /// `fa-solid fa-border-none`.
    pub const BORDER_NONE: Icon = Icon::new(Style::Solid, "border-none", '\u{f850}', "\u{f850}");
    /// `fa-solid fa-border-style`.
    pub const BORDER_STYLE: Icon = Icon::new(Style::Solid, "border-style", '\u{f853}', "\u{f853}");
    /// `fa-solid fa-border-top-left`.
    pub const BORDER_TOP_LEFT: Icon =
        Icon::new(Style::Solid, "border-top-left", '\u{f853}', "\u{f853}");
    /// `fa-solid fa-bore-hole`.
    pub const BORE_HOLE: Icon = Icon::new(Style::Solid, "bore-hole", '\u{e4c3}', "\u{e4c3}");
    /// `fa-solid fa-bottle-droplet`.
    pub const BOTTLE_DROPLET: Icon =
        Icon::new(Style::Solid, "bottle-droplet", '\u{e4c4}', "\u{e4c4}");
    /// `fa-solid fa-bottle-water`.
    pub const BOTTLE_WATER: Icon = Icon::new(Style::Solid, "bottle-water", '\u{e4c5}', "\u{e4c5}");
    /// `fa-solid fa-bowl-food`.
    pub const BOWL_FOOD: Icon = Icon::new(Style::Solid, "bowl-food", '\u{e4c6}', "\u{e4c6}");
    /// `fa-solid fa-bowl-rice`.
    pub const BOWL_RICE: Icon = Icon::new(Style::Solid, "bowl-rice", '\u{e2eb}', "\u{e2eb}");
    /// `fa-solid fa-bowling-ball`.
    pub const BOWLING_BALL: Icon = Icon::new(Style::Solid, "bowling-ball", '\u{f436}', "\u{f436}");
    /// `fa-solid fa-box`.
    pub const BOX: Icon = Icon::new(Style::Solid, "box", '\u{f466}', "\u{f466}");
    /// `fa-solid fa-box-archive`.
    pub const BOX_ARCHIVE: Icon = Icon::new(Style::Solid, "box-archive", '\u{f187}', "\u{f187}");
    /// `fa-solid fa-box-open`.
    pub const BOX_OPEN: Icon = Icon::new(Style::Solid, "box-open", '\u{f49e}', "\u{f49e}");
    /// `fa-solid fa-box-tissue`.
    pub const BOX_TISSUE: Icon = Icon::new(Style::Solid, "box-tissue", '\u{e05b}', "\u{e05b}");
    /// `fa-solid fa-boxes`.
    pub const BOXES: Icon = Icon::new(Style::Solid, "boxes", '\u{f468}', "\u{f468}");
    /// `fa-solid fa-boxes-alt`.
    pub const BOXES_ALT: Icon = Icon::new(Style::Solid, "boxes-alt", '\u{f468}', "\u{f468}");
    /// `fa-solid fa-boxes-packing`.
    pub const BOXES_PACKING: Icon =
        Icon::new(Style::Solid, "boxes-packing", '\u{e4c7}', "\u{e4c7}");
    /// `fa-solid fa-boxes-stacked`.
    pub const BOXES_STACKED: Icon =
        Icon::new(Style::Solid, "boxes-stacked", '\u{f468}', "\u{f468}");
    /// `fa-solid fa-braille`.
    pub const BRAILLE: Icon = Icon::new(Style::Solid, "braille", '\u{f2a1}', "\u{f2a1}");
    /// `fa-solid fa-brain`.
    pub const BRAIN: Icon = Icon::new(Style::Solid, "brain", '\u{f5dc}', "\u{f5dc}");
    /// `fa-solid fa-brazilian-real-sign`.
    pub const BRAZILIAN_REAL_SIGN: Icon =
        Icon::new(Style::Solid, "brazilian-real-sign", '\u{e46c}', "\u{e46c}");
    /// `fa-solid fa-bread-slice`.
    pub const BREAD_SLICE: Icon = Icon::new(Style::Solid, "bread-slice", '\u{f7ec}', "\u{f7ec}");
    /// `fa-solid fa-bridge`.
    pub const BRIDGE: Icon = Icon::new(Style::Solid, "bridge", '\u{e4c8}', "\u{e4c8}");
    /// `fa-solid fa-bridge-circle-check`.
    pub const BRIDGE_CIRCLE_CHECK: Icon =
        Icon::new(Style::Solid, "bridge-circle-check", '\u{e4c9}', "\u{e4c9}");
    /// `fa-solid fa-bridge-circle-exclamation`.
    pub const BRIDGE_CIRCLE_EXCLAMATION: Icon = Icon::new(
        Style::Solid,
        "bridge-circle-exclamation",
        '\u{e4ca}',
        "\u{e4ca}",
    );
    /// `fa-solid fa-bridge-circle-xmark`.
    pub const BRIDGE_CIRCLE_XMARK: Icon =
        Icon::new(Style::Solid, "bridge-circle-xmark", '\u{e4cb}', "\u{e4cb}");
    /// `fa-solid fa-bridge-lock`.
    pub const BRIDGE_LOCK: Icon = Icon::new(Style::Solid, "bridge-lock", '\u{e4cc}', "\u{e4cc}");
    /// `fa-solid fa-bridge-water`.
    pub const BRIDGE_WATER: Icon = Icon::new(Style::Solid, "bridge-water", '\u{e4ce}', "\u{e4ce}");
    /// `fa-solid fa-briefcase`.
    pub const BRIEFCASE: Icon = Icon::new(Style::Solid, "briefcase", '\u{f0b1}', "\u{f0b1}");
    /// `fa-solid fa-briefcase-clock`.
    pub const BRIEFCASE_CLOCK: Icon =
        Icon::new(Style::Solid, "briefcase-clock", '\u{f64a}', "\u{f64a}");
    /// `fa-solid fa-briefcase-medical`.
    pub const BRIEFCASE_MEDICAL: Icon =
        Icon::new(Style::Solid, "briefcase-medical", '\u{f469}', "\u{f469}");
    /// `fa-solid fa-broadcast-tower`.
    pub const BROADCAST_TOWER: Icon =
        Icon::new(Style::Solid, "broadcast-tower", '\u{f519}', "\u{f519}");
    /// `fa-solid fa-broom`.
    pub const BROOM: Icon = Icon::new(Style::Solid, "broom", '\u{f51a}', "\u{f51a}");
    /// `fa-solid fa-broom-ball`.
    pub const BROOM_BALL: Icon = Icon::new(Style::Solid, "broom-ball", '\u{f458}', "\u{f458}");
    /// `fa-solid fa-brush`.
    pub const BRUSH: Icon = Icon::new(Style::Solid, "brush", '\u{f55d}', "\u{f55d}");
    /// `fa-solid fa-bucket`.
    pub const BUCKET: Icon = Icon::new(Style::Solid, "bucket", '\u{e4cf}', "\u{e4cf}");
    /// `fa-solid fa-bug`.
    pub const BUG: Icon = Icon::new(Style::Solid, "bug", '\u{f188}', "\u{f188}");
    /// `fa-solid fa-bug-slash`.
    pub const BUG_SLASH: Icon = Icon::new(Style::Solid, "bug-slash", '\u{e490}', "\u{e490}");
    /// `fa-solid fa-bugs`.
    pub const BUGS: Icon = Icon::new(Style::Solid, "bugs", '\u{e4d0}', "\u{e4d0}");
    /// `fa-solid fa-building`.
    pub const BUILDING: Icon = Icon::new(Style::Solid, "building", '\u{f1ad}', "\u{f1ad}");
    /// `fa-solid fa-building-circle-arrow-right`.
    pub const BUILDING_CIRCLE_ARROW_RIGHT: Icon = Icon::new(
        Style::Solid,
        "building-circle-arrow-right",
        '\u{e4d1}',
        "\u{e4d1}",
    );
    /// `fa-solid fa-building-circle-check`.
    pub const BUILDING_CIRCLE_CHECK: Icon = Icon::new(
        Style::Solid,
        "building-circle-check",
        '\u{e4d2}',
        "\u{e4d2}",
    );
    /// `fa-solid fa-building-circle-exclamation`.
    pub const BUILDING_CIRCLE_EXCLAMATION: Icon = Icon::new(
        Style::Solid,
        "building-circle-exclamation",
        '\u{e4d3}',
        "\u{e4d3}",
    );
    /// `fa-solid fa-building-circle-xmark`.
    pub const BUILDING_CIRCLE_XMARK: Icon = Icon::new(
        Style::Solid,
        "building-circle-xmark",
        '\u{e4d4}',
        "\u{e4d4}",
    );
    /// `fa-solid fa-building-columns`.
    pub const BUILDING_COLUMNS: Icon =
        Icon::new(Style::Solid, "building-columns", '\u{f19c}', "\u{f19c}");
    /// `fa-solid fa-building-flag`.
    pub const BUILDING_FLAG: Icon =
        Icon::new(Style::Solid, "building-flag", '\u{e4d5}', "\u{e4d5}");
    /// `fa-solid fa-building-lock`.
    pub const BUILDING_LOCK: Icon =
        Icon::new(Style::Solid, "building-lock", '\u{e4d6}', "\u{e4d6}");
    /// `fa-solid fa-building-ngo`.
    pub const BUILDING_NGO: Icon = Icon::new(Style::Solid, "building-ngo", '\u{e4d7}', "\u{e4d7}");
    /// `fa-solid fa-building-shield`.
    pub const BUILDING_SHIELD: Icon =
        Icon::new(Style::Solid, "building-shield", '\u{e4d8}', "\u{e4d8}");
    /// `fa-solid fa-building-un`.
    pub const BUILDING_UN: Icon = Icon::new(Style::Solid, "building-un", '\u{e4d9}', "\u{e4d9}");
    /// `fa-solid fa-building-user`.
    pub const BUILDING_USER: Icon =
        Icon::new(Style::Solid, "building-user", '\u{e4da}', "\u{e4da}");
    /// `fa-solid fa-building-wheat`.
    pub const BUILDING_WHEAT: Icon =
        Icon::new(Style::Solid, "building-wheat", '\u{e4db}', "\u{e4db}");
    /// `fa-solid fa-bullhorn`.
    pub const BULLHORN: Icon = Icon::new(Style::Solid, "bullhorn", '\u{f0a1}', "\u{f0a1}");
    /// `fa-solid fa-bullseye`.
    pub const BULLSEYE: Icon = Icon::new(Style::Solid, "bullseye", '\u{f140}', "\u{f140}");
    /// `fa-solid fa-burger`.
    pub const BURGER: Icon = Icon::new(Style::Solid, "burger", '\u{f805}', "\u{f805}");
    /// `fa-solid fa-burn`.
    pub const BURN: Icon = Icon::new(Style::Solid, "burn", '\u{f46a}', "\u{f46a}");
    /// `fa-solid fa-burst`.
    pub const BURST: Icon = Icon::new(Style::Solid, "burst", '\u{e4dc}', "\u{e4dc}");
    /// `fa-solid fa-bus`.
    pub const BUS: Icon = Icon::new(Style::Solid, "bus", '\u{f207}', "\u{f207}");
    /// `fa-solid fa-bus-alt`.
    pub const BUS_ALT: Icon = Icon::new(Style::Solid, "bus-alt", '\u{f55e}', "\u{f55e}");
    /// `fa-solid fa-bus-side`.
    pub const BUS_SIDE: Icon = Icon::new(Style::Solid, "bus-side", '\u{e81d}', "\u{e81d}");
    /// `fa-solid fa-bus-simple`.
    pub const BUS_SIMPLE: Icon = Icon::new(Style::Solid, "bus-simple", '\u{f55e}', "\u{f55e}");
    /// `fa-solid fa-business-time`.
    pub const BUSINESS_TIME: Icon =
        Icon::new(Style::Solid, "business-time", '\u{f64a}', "\u{f64a}");
    /// `fa-solid fa-c`.
    pub const C: Icon = Icon::new(Style::Solid, "c", '\u{43}', "\u{43}");
    /// `fa-solid fa-cab`.
    pub const CAB: Icon = Icon::new(Style::Solid, "cab", '\u{f1ba}', "\u{f1ba}");
    /// `fa-solid fa-cable-car`.
    pub const CABLE_CAR: Icon = Icon::new(Style::Solid, "cable-car", '\u{f7da}', "\u{f7da}");
    /// `fa-solid fa-cake`.
    pub const CAKE: Icon = Icon::new(Style::Solid, "cake", '\u{f1fd}', "\u{f1fd}");
    /// `fa-solid fa-cake-candles`.
    pub const CAKE_CANDLES: Icon = Icon::new(Style::Solid, "cake-candles", '\u{f1fd}', "\u{f1fd}");
    /// `fa-solid fa-calculator`.
    pub const CALCULATOR: Icon = Icon::new(Style::Solid, "calculator", '\u{f1ec}', "\u{f1ec}");
    /// `fa-solid fa-calendar`.
    pub const CALENDAR: Icon = Icon::new(Style::Solid, "calendar", '\u{f133}', "\u{f133}");
    /// `fa-solid fa-calendar-alt`.
    pub const CALENDAR_ALT: Icon = Icon::new(Style::Solid, "calendar-alt", '\u{f073}', "\u{f073}");
    /// `fa-solid fa-calendar-check`.
    pub const CALENDAR_CHECK: Icon =
        Icon::new(Style::Solid, "calendar-check", '\u{f274}', "\u{f274}");
    /// `fa-solid fa-calendar-day`.
    pub const CALENDAR_DAY: Icon = Icon::new(Style::Solid, "calendar-day", '\u{f783}', "\u{f783}");
    /// `fa-solid fa-calendar-days`.
    pub const CALENDAR_DAYS: Icon =
        Icon::new(Style::Solid, "calendar-days", '\u{f073}', "\u{f073}");
    /// `fa-solid fa-calendar-minus`.
    pub const CALENDAR_MINUS: Icon =
        Icon::new(Style::Solid, "calendar-minus", '\u{f272}', "\u{f272}");
    /// `fa-solid fa-calendar-plus`.
    pub const CALENDAR_PLUS: Icon =
        Icon::new(Style::Solid, "calendar-plus", '\u{f271}', "\u{f271}");
    /// `fa-solid fa-calendar-times`.
    pub const CALENDAR_TIMES: Icon =
        Icon::new(Style::Solid, "calendar-times", '\u{f273}', "\u{f273}");
    /// `fa-solid fa-calendar-week`.
    pub const CALENDAR_WEEK: Icon =
        Icon::new(Style::Solid, "calendar-week", '\u{f784}', "\u{f784}");
    /// `fa-solid fa-calendar-xmark`.
    pub const CALENDAR_XMARK: Icon =
        Icon::new(Style::Solid, "calendar-xmark", '\u{f273}', "\u{f273}");
    /// `fa-solid fa-camera`.
    pub const CAMERA: Icon = Icon::new(Style::Solid, "camera", '\u{f030}', "\u{f030}");
    /// `fa-solid fa-camera-alt`.
    pub const CAMERA_ALT: Icon = Icon::new(Style::Solid, "camera-alt", '\u{f030}', "\u{f030}");
    /// `fa-solid fa-camera-retro`.
    pub const CAMERA_RETRO: Icon = Icon::new(Style::Solid, "camera-retro", '\u{f083}', "\u{f083}");
    /// `fa-solid fa-camera-rotate`.
    pub const CAMERA_ROTATE: Icon =
        Icon::new(Style::Solid, "camera-rotate", '\u{e0d8}', "\u{e0d8}");
    /// `fa-solid fa-campground`.
    pub const CAMPGROUND: Icon = Icon::new(Style::Solid, "campground", '\u{f6bb}', "\u{f6bb}");
    /// `fa-solid fa-cancel`.
    pub const CANCEL: Icon = Icon::new(Style::Solid, "cancel", '\u{f05e}', "\u{f05e}");
    /// `fa-solid fa-cancer`.
    pub const CANCER: Icon = Icon::new(Style::Solid, "cancer", '\u{e847}', "\u{e847}");
    /// `fa-solid fa-candy-cane`.
    pub const CANDY_CANE: Icon = Icon::new(Style::Solid, "candy-cane", '\u{f786}', "\u{f786}");
    /// `fa-solid fa-cannabis`.
    pub const CANNABIS: Icon = Icon::new(Style::Solid, "cannabis", '\u{f55f}', "\u{f55f}");
    /// `fa-solid fa-capricorn`.
    pub const CAPRICORN: Icon = Icon::new(Style::Solid, "capricorn", '\u{e848}', "\u{e848}");
    /// `fa-solid fa-capsules`.
    pub const CAPSULES: Icon = Icon::new(Style::Solid, "capsules", '\u{f46b}', "\u{f46b}");
    /// `fa-solid fa-car`.
    pub const CAR: Icon = Icon::new(Style::Solid, "car", '\u{f1b9}', "\u{f1b9}");
    /// `fa-solid fa-car-alt`.
    pub const CAR_ALT: Icon = Icon::new(Style::Solid, "car-alt", '\u{f5de}', "\u{f5de}");
    /// `fa-solid fa-car-battery`.
    pub const CAR_BATTERY: Icon = Icon::new(Style::Solid, "car-battery", '\u{f5df}', "\u{f5df}");
    /// `fa-solid fa-car-burst`.
    pub const CAR_BURST: Icon = Icon::new(Style::Solid, "car-burst", '\u{f5e1}', "\u{f5e1}");
    /// `fa-solid fa-car-crash`.
    pub const CAR_CRASH: Icon = Icon::new(Style::Solid, "car-crash", '\u{f5e1}', "\u{f5e1}");
    /// `fa-solid fa-car-on`.
    pub const CAR_ON: Icon = Icon::new(Style::Solid, "car-on", '\u{e4dd}', "\u{e4dd}");
    /// `fa-solid fa-car-rear`.
    pub const CAR_REAR: Icon = Icon::new(Style::Solid, "car-rear", '\u{f5de}', "\u{f5de}");
    /// `fa-solid fa-car-side`.
    pub const CAR_SIDE: Icon = Icon::new(Style::Solid, "car-side", '\u{f5e4}', "\u{f5e4}");
    /// `fa-solid fa-car-tunnel`.
    pub const CAR_TUNNEL: Icon = Icon::new(Style::Solid, "car-tunnel", '\u{e4de}', "\u{e4de}");
    /// `fa-solid fa-caravan`.
    pub const CARAVAN: Icon = Icon::new(Style::Solid, "caravan", '\u{f8ff}', "\u{f8ff}");
    /// `fa-solid fa-caret-down`.
    pub const CARET_DOWN: Icon = Icon::new(Style::Solid, "caret-down", '\u{f0d7}', "\u{f0d7}");
    /// `fa-solid fa-caret-left`.
    pub const CARET_LEFT: Icon = Icon::new(Style::Solid, "caret-left", '\u{f0d9}', "\u{f0d9}");
    /// `fa-solid fa-caret-right`.
    pub const CARET_RIGHT: Icon = Icon::new(Style::Solid, "caret-right", '\u{f0da}', "\u{f0da}");
    /// `fa-solid fa-caret-square-down`.
    pub const CARET_SQUARE_DOWN: Icon =
        Icon::new(Style::Solid, "caret-square-down", '\u{f150}', "\u{f150}");
    /// `fa-solid fa-caret-square-left`.
    pub const CARET_SQUARE_LEFT: Icon =
        Icon::new(Style::Solid, "caret-square-left", '\u{f191}', "\u{f191}");
    /// `fa-solid fa-caret-square-right`.
    pub const CARET_SQUARE_RIGHT: Icon =
        Icon::new(Style::Solid, "caret-square-right", '\u{f152}', "\u{f152}");
    /// `fa-solid fa-caret-square-up`.
    pub const CARET_SQUARE_UP: Icon =
        Icon::new(Style::Solid, "caret-square-up", '\u{f151}', "\u{f151}");
    /// `fa-solid fa-caret-up`.
    pub const CARET_UP: Icon = Icon::new(Style::Solid, "caret-up", '\u{f0d8}', "\u{f0d8}");
    /// `fa-solid fa-carriage-baby`.
    pub const CARRIAGE_BABY: Icon =
        Icon::new(Style::Solid, "carriage-baby", '\u{f77d}', "\u{f77d}");
    /// `fa-solid fa-carrot`.
    pub const CARROT: Icon = Icon::new(Style::Solid, "carrot", '\u{f787}', "\u{f787}");
    /// `fa-solid fa-cart-arrow-down`.
    pub const CART_ARROW_DOWN: Icon =
        Icon::new(Style::Solid, "cart-arrow-down", '\u{f218}', "\u{f218}");
    /// `fa-solid fa-cart-flatbed`.
    pub const CART_FLATBED: Icon = Icon::new(Style::Solid, "cart-flatbed", '\u{f474}', "\u{f474}");
    /// `fa-solid fa-cart-flatbed-suitcase`.
    pub const CART_FLATBED_SUITCASE: Icon = Icon::new(
        Style::Solid,
        "cart-flatbed-suitcase",
        '\u{f59d}',
        "\u{f59d}",
    );
    /// `fa-solid fa-cart-plus`.
    pub const CART_PLUS: Icon = Icon::new(Style::Solid, "cart-plus", '\u{f217}', "\u{f217}");
    /// `fa-solid fa-cart-shopping`.
    pub const CART_SHOPPING: Icon =
        Icon::new(Style::Solid, "cart-shopping", '\u{f07a}', "\u{f07a}");
    /// `fa-solid fa-cash-register`.
    pub const CASH_REGISTER: Icon =
        Icon::new(Style::Solid, "cash-register", '\u{f788}', "\u{f788}");
    /// `fa-solid fa-cat`.
    pub const CAT: Icon = Icon::new(Style::Solid, "cat", '\u{f6be}', "\u{f6be}");
    /// `fa-solid fa-cedi-sign`.
    pub const CEDI_SIGN: Icon = Icon::new(Style::Solid, "cedi-sign", '\u{e0df}', "\u{e0df}");
    /// `fa-solid fa-cent-sign`.
    pub const CENT_SIGN: Icon = Icon::new(Style::Solid, "cent-sign", '\u{e3f5}', "\u{e3f5}");
    /// `fa-solid fa-certificate`.
    pub const CERTIFICATE: Icon = Icon::new(Style::Solid, "certificate", '\u{f0a3}', "\u{f0a3}");
    /// `fa-solid fa-chain`.
    pub const CHAIN: Icon = Icon::new(Style::Solid, "chain", '\u{f0c1}', "\u{f0c1}");
    /// `fa-solid fa-chain-broken`.
    pub const CHAIN_BROKEN: Icon = Icon::new(Style::Solid, "chain-broken", '\u{f127}', "\u{f127}");
    /// `fa-solid fa-chain-slash`.
    pub const CHAIN_SLASH: Icon = Icon::new(Style::Solid, "chain-slash", '\u{f127}', "\u{f127}");
    /// `fa-solid fa-chair`.
    pub const CHAIR: Icon = Icon::new(Style::Solid, "chair", '\u{f6c0}', "\u{f6c0}");
    /// `fa-solid fa-chalkboard`.
    pub const CHALKBOARD: Icon = Icon::new(Style::Solid, "chalkboard", '\u{f51b}', "\u{f51b}");
    /// `fa-solid fa-chalkboard-teacher`.
    pub const CHALKBOARD_TEACHER: Icon =
        Icon::new(Style::Solid, "chalkboard-teacher", '\u{f51c}', "\u{f51c}");
    /// `fa-solid fa-chalkboard-user`.
    pub const CHALKBOARD_USER: Icon =
        Icon::new(Style::Solid, "chalkboard-user", '\u{f51c}', "\u{f51c}");
    /// `fa-solid fa-champagne-glasses`.
    pub const CHAMPAGNE_GLASSES: Icon =
        Icon::new(Style::Solid, "champagne-glasses", '\u{f79f}', "\u{f79f}");
    /// `fa-solid fa-charging-station`.
    pub const CHARGING_STATION: Icon =
        Icon::new(Style::Solid, "charging-station", '\u{f5e7}', "\u{f5e7}");
    /// `fa-solid fa-chart-area`.
    pub const CHART_AREA: Icon = Icon::new(Style::Solid, "chart-area", '\u{f1fe}', "\u{f1fe}");
    /// `fa-solid fa-chart-bar`.
    pub const CHART_BAR: Icon = Icon::new(Style::Solid, "chart-bar", '\u{f080}', "\u{f080}");
    /// `fa-solid fa-chart-column`.
    pub const CHART_COLUMN: Icon = Icon::new(Style::Solid, "chart-column", '\u{e0e3}', "\u{e0e3}");
    /// `fa-solid fa-chart-diagram`.
    pub const CHART_DIAGRAM: Icon =
        Icon::new(Style::Solid, "chart-diagram", '\u{e695}', "\u{e695}");
    /// `fa-solid fa-chart-gantt`.
    pub const CHART_GANTT: Icon = Icon::new(Style::Solid, "chart-gantt", '\u{e0e4}', "\u{e0e4}");
    /// `fa-solid fa-chart-line`.
    pub const CHART_LINE: Icon = Icon::new(Style::Solid, "chart-line", '\u{f201}', "\u{f201}");
    /// `fa-solid fa-chart-pie`.
    pub const CHART_PIE: Icon = Icon::new(Style::Solid, "chart-pie", '\u{f200}', "\u{f200}");
    /// `fa-solid fa-chart-simple`.
    pub const CHART_SIMPLE: Icon = Icon::new(Style::Solid, "chart-simple", '\u{e473}', "\u{e473}");
    /// `fa-solid fa-check`.
    pub const CHECK: Icon = Icon::new(Style::Solid, "check", '\u{f00c}', "\u{f00c}");
    /// `fa-solid fa-check-circle`.
    pub const CHECK_CIRCLE: Icon = Icon::new(Style::Solid, "check-circle", '\u{f058}', "\u{f058}");
    /// `fa-solid fa-check-double`.
    pub const CHECK_DOUBLE: Icon = Icon::new(Style::Solid, "check-double", '\u{f560}', "\u{f560}");
    /// `fa-solid fa-check-square`.
    pub const CHECK_SQUARE: Icon = Icon::new(Style::Solid, "check-square", '\u{f14a}', "\u{f14a}");
    /// `fa-solid fa-check-to-slot`.
    pub const CHECK_TO_SLOT: Icon =
        Icon::new(Style::Solid, "check-to-slot", '\u{f772}', "\u{f772}");
    /// `fa-solid fa-cheese`.
    pub const CHEESE: Icon = Icon::new(Style::Solid, "cheese", '\u{f7ef}', "\u{f7ef}");
    /// `fa-solid fa-chess`.
    pub const CHESS: Icon = Icon::new(Style::Solid, "chess", '\u{f439}', "\u{f439}");
    /// `fa-solid fa-chess-bishop`.
    pub const CHESS_BISHOP: Icon = Icon::new(Style::Solid, "chess-bishop", '\u{f43a}', "\u{f43a}");
    /// `fa-solid fa-chess-board`.
    pub const CHESS_BOARD: Icon = Icon::new(Style::Solid, "chess-board", '\u{f43c}', "\u{f43c}");
    /// `fa-solid fa-chess-king`.
    pub const CHESS_KING: Icon = Icon::new(Style::Solid, "chess-king", '\u{f43f}', "\u{f43f}");
    /// `fa-solid fa-chess-knight`.
    pub const CHESS_KNIGHT: Icon = Icon::new(Style::Solid, "chess-knight", '\u{f441}', "\u{f441}");
    /// `fa-solid fa-chess-pawn`.
    pub const CHESS_PAWN: Icon = Icon::new(Style::Solid, "chess-pawn", '\u{f443}', "\u{f443}");
    /// `fa-solid fa-chess-queen`.
    pub const CHESS_QUEEN: Icon = Icon::new(Style::Solid, "chess-queen", '\u{f445}', "\u{f445}");
    /// `fa-solid fa-chess-rook`.
    pub const CHESS_ROOK: Icon = Icon::new(Style::Solid, "chess-rook", '\u{f447}', "\u{f447}");
    /// `fa-solid fa-chevron-circle-down`.
    pub const CHEVRON_CIRCLE_DOWN: Icon =
        Icon::new(Style::Solid, "chevron-circle-down", '\u{f13a}', "\u{f13a}");
    /// `fa-solid fa-chevron-circle-left`.
    pub const CHEVRON_CIRCLE_LEFT: Icon =
        Icon::new(Style::Solid, "chevron-circle-left", '\u{f137}', "\u{f137}");
    /// `fa-solid fa-chevron-circle-right`.
    pub const CHEVRON_CIRCLE_RIGHT: Icon =
        Icon::new(Style::Solid, "chevron-circle-right", '\u{f138}', "\u{f138}");
    /// `fa-solid fa-chevron-circle-up`.
    pub const CHEVRON_CIRCLE_UP: Icon =
        Icon::new(Style::Solid, "chevron-circle-up", '\u{f139}', "\u{f139}");
    /// `fa-solid fa-chevron-down`.
    pub const CHEVRON_DOWN: Icon = Icon::new(Style::Solid, "chevron-down", '\u{f078}', "\u{f078}");
    /// `fa-solid fa-chevron-left`.
    pub const CHEVRON_LEFT: Icon = Icon::new(Style::Solid, "chevron-left", '\u{f053}', "\u{f053}");
    /// `fa-solid fa-chevron-right`.
    pub const CHEVRON_RIGHT: Icon =
        Icon::new(Style::Solid, "chevron-right", '\u{f054}', "\u{f054}");
    /// `fa-solid fa-chevron-up`.
    pub const CHEVRON_UP: Icon = Icon::new(Style::Solid, "chevron-up", '\u{f077}', "\u{f077}");
    /// `fa-solid fa-child`.
    pub const CHILD: Icon = Icon::new(Style::Solid, "child", '\u{f1ae}', "\u{f1ae}");
    /// `fa-solid fa-child-combatant`.
    pub const CHILD_COMBATANT: Icon =
        Icon::new(Style::Solid, "child-combatant", '\u{e4e0}', "\u{e4e0}");
    /// `fa-solid fa-child-dress`.
    pub const CHILD_DRESS: Icon = Icon::new(Style::Solid, "child-dress", '\u{e59c}', "\u{e59c}");
    /// `fa-solid fa-child-reaching`.
    pub const CHILD_REACHING: Icon =
        Icon::new(Style::Solid, "child-reaching", '\u{e59d}', "\u{e59d}");
    /// `fa-solid fa-child-rifle`.
    pub const CHILD_RIFLE: Icon = Icon::new(Style::Solid, "child-rifle", '\u{e4e0}', "\u{e4e0}");
    /// `fa-solid fa-children`.
    pub const CHILDREN: Icon = Icon::new(Style::Solid, "children", '\u{e4e1}', "\u{e4e1}");
    /// `fa-solid fa-church`.
    pub const CHURCH: Icon = Icon::new(Style::Solid, "church", '\u{f51d}', "\u{f51d}");
    /// `fa-solid fa-circle`.
    pub const CIRCLE: Icon = Icon::new(Style::Solid, "circle", '\u{f111}', "\u{f111}");
    /// `fa-solid fa-circle-arrow-down`.
    pub const CIRCLE_ARROW_DOWN: Icon =
        Icon::new(Style::Solid, "circle-arrow-down", '\u{f0ab}', "\u{f0ab}");
    /// `fa-solid fa-circle-arrow-left`.
    pub const CIRCLE_ARROW_LEFT: Icon =
        Icon::new(Style::Solid, "circle-arrow-left", '\u{f0a8}', "\u{f0a8}");
    /// `fa-solid fa-circle-arrow-right`.
    pub const CIRCLE_ARROW_RIGHT: Icon =
        Icon::new(Style::Solid, "circle-arrow-right", '\u{f0a9}', "\u{f0a9}");
    /// `fa-solid fa-circle-arrow-up`.
    pub const CIRCLE_ARROW_UP: Icon =
        Icon::new(Style::Solid, "circle-arrow-up", '\u{f0aa}', "\u{f0aa}");
    /// `fa-solid fa-circle-check`.
    pub const CIRCLE_CHECK: Icon = Icon::new(Style::Solid, "circle-check", '\u{f058}', "\u{f058}");
    /// `fa-solid fa-circle-chevron-down`.
    pub const CIRCLE_CHEVRON_DOWN: Icon =
        Icon::new(Style::Solid, "circle-chevron-down", '\u{f13a}', "\u{f13a}");
    /// `fa-solid fa-circle-chevron-left`.
    pub const CIRCLE_CHEVRON_LEFT: Icon =
        Icon::new(Style::Solid, "circle-chevron-left", '\u{f137}', "\u{f137}");
    /// `fa-solid fa-circle-chevron-right`.
    pub const CIRCLE_CHEVRON_RIGHT: Icon =
        Icon::new(Style::Solid, "circle-chevron-right", '\u{f138}', "\u{f138}");
    /// `fa-solid fa-circle-chevron-up`.
    pub const CIRCLE_CHEVRON_UP: Icon =
        Icon::new(Style::Solid, "circle-chevron-up", '\u{f139}', "\u{f139}");
    /// `fa-solid fa-circle-dollar-to-slot`.
    pub const CIRCLE_DOLLAR_TO_SLOT: Icon = Icon::new(
        Style::Solid,
        "circle-dollar-to-slot",
        '\u{f4b9}',
        "\u{f4b9}",
    );
    /// `fa-solid fa-circle-dot`.
    pub const CIRCLE_DOT: Icon = Icon::new(Style::Solid, "circle-dot", '\u{f192}', "\u{f192}");
    /// `fa-solid fa-circle-down`.
    pub const CIRCLE_DOWN: Icon = Icon::new(Style::Solid, "circle-down", '\u{f358}', "\u{f358}");
    /// `fa-solid fa-circle-exclamation`.
    pub const CIRCLE_EXCLAMATION: Icon =
        Icon::new(Style::Solid, "circle-exclamation", '\u{f06a}', "\u{f06a}");
    /// `fa-solid fa-circle-h`.
    pub const CIRCLE_H: Icon = Icon::new(Style::Solid, "circle-h", '\u{f47e}', "\u{f47e}");
    /// `fa-solid fa-circle-half-stroke`.
    pub const CIRCLE_HALF_STROKE: Icon =
        Icon::new(Style::Solid, "circle-half-stroke", '\u{f042}', "\u{f042}");
    /// `fa-solid fa-circle-info`.
    pub const CIRCLE_INFO: Icon = Icon::new(Style::Solid, "circle-info", '\u{f05a}', "\u{f05a}");
    /// `fa-solid fa-circle-left`.
    pub const CIRCLE_LEFT: Icon = Icon::new(Style::Solid, "circle-left", '\u{f359}', "\u{f359}");
    /// `fa-solid fa-circle-minus`.
    pub const CIRCLE_MINUS: Icon = Icon::new(Style::Solid, "circle-minus", '\u{f056}', "\u{f056}");
    /// `fa-solid fa-circle-nodes`.
    pub const CIRCLE_NODES: Icon = Icon::new(Style::Solid, "circle-nodes", '\u{e4e2}', "\u{e4e2}");
    /// `fa-solid fa-circle-notch`.
    pub const CIRCLE_NOTCH: Icon = Icon::new(Style::Solid, "circle-notch", '\u{f1ce}', "\u{f1ce}");
    /// `fa-solid fa-circle-pause`.
    pub const CIRCLE_PAUSE: Icon = Icon::new(Style::Solid, "circle-pause", '\u{f28b}', "\u{f28b}");
    /// `fa-solid fa-circle-play`.
    pub const CIRCLE_PLAY: Icon = Icon::new(Style::Solid, "circle-play", '\u{f144}', "\u{f144}");
    /// `fa-solid fa-circle-plus`.
    pub const CIRCLE_PLUS: Icon = Icon::new(Style::Solid, "circle-plus", '\u{f055}', "\u{f055}");
    /// `fa-solid fa-circle-question`.
    pub const CIRCLE_QUESTION: Icon =
        Icon::new(Style::Solid, "circle-question", '\u{f059}', "\u{f059}");
    /// `fa-solid fa-circle-radiation`.
    pub const CIRCLE_RADIATION: Icon =
        Icon::new(Style::Solid, "circle-radiation", '\u{f7ba}', "\u{f7ba}");
    /// `fa-solid fa-circle-right`.
    pub const CIRCLE_RIGHT: Icon = Icon::new(Style::Solid, "circle-right", '\u{f35a}', "\u{f35a}");
    /// `fa-solid fa-circle-stop`.
    pub const CIRCLE_STOP: Icon = Icon::new(Style::Solid, "circle-stop", '\u{f28d}', "\u{f28d}");
    /// `fa-solid fa-circle-up`.
    pub const CIRCLE_UP: Icon = Icon::new(Style::Solid, "circle-up", '\u{f35b}', "\u{f35b}");
    /// `fa-solid fa-circle-user`.
    pub const CIRCLE_USER: Icon = Icon::new(Style::Solid, "circle-user", '\u{f2bd}', "\u{f2bd}");
    /// `fa-solid fa-circle-xmark`.
    pub const CIRCLE_XMARK: Icon = Icon::new(Style::Solid, "circle-xmark", '\u{f057}', "\u{f057}");
    /// `fa-solid fa-city`.
    pub const CITY: Icon = Icon::new(Style::Solid, "city", '\u{f64f}', "\u{f64f}");
    /// `fa-solid fa-clapperboard`.
    pub const CLAPPERBOARD: Icon = Icon::new(Style::Solid, "clapperboard", '\u{e131}', "\u{e131}");
    /// `fa-solid fa-clinic-medical`.
    pub const CLINIC_MEDICAL: Icon =
        Icon::new(Style::Solid, "clinic-medical", '\u{f7f2}', "\u{f7f2}");
    /// `fa-solid fa-clipboard`.
    pub const CLIPBOARD: Icon = Icon::new(Style::Solid, "clipboard", '\u{f328}', "\u{f328}");
    /// `fa-solid fa-clipboard-check`.
    pub const CLIPBOARD_CHECK: Icon =
        Icon::new(Style::Solid, "clipboard-check", '\u{f46c}', "\u{f46c}");
    /// `fa-solid fa-clipboard-list`.
    pub const CLIPBOARD_LIST: Icon =
        Icon::new(Style::Solid, "clipboard-list", '\u{f46d}', "\u{f46d}");
    /// `fa-solid fa-clipboard-question`.
    pub const CLIPBOARD_QUESTION: Icon =
        Icon::new(Style::Solid, "clipboard-question", '\u{e4e3}', "\u{e4e3}");
    /// `fa-solid fa-clipboard-user`.
    pub const CLIPBOARD_USER: Icon =
        Icon::new(Style::Solid, "clipboard-user", '\u{f7f3}', "\u{f7f3}");
    /// `fa-solid fa-clock`.
    pub const CLOCK: Icon = Icon::new(Style::Solid, "clock", '\u{f017}', "\u{f017}");
    /// `fa-solid fa-clock-four`.
    pub const CLOCK_FOUR: Icon = Icon::new(Style::Solid, "clock-four", '\u{f017}', "\u{f017}");
    /// `fa-solid fa-clock-rotate-left`.
    pub const CLOCK_ROTATE_LEFT: Icon =
        Icon::new(Style::Solid, "clock-rotate-left", '\u{f1da}', "\u{f1da}");
    /// `fa-solid fa-clone`.
    pub const CLONE: Icon = Icon::new(Style::Solid, "clone", '\u{f24d}', "\u{f24d}");
    /// `fa-solid fa-close`.
    pub const CLOSE: Icon = Icon::new(Style::Solid, "close", '\u{f00d}', "\u{f00d}");
    /// `fa-solid fa-closed-captioning`.
    pub const CLOSED_CAPTIONING: Icon =
        Icon::new(Style::Solid, "closed-captioning", '\u{f20a}', "\u{f20a}");
    /// `fa-solid fa-closed-captioning-slash`.
    pub const CLOSED_CAPTIONING_SLASH: Icon = Icon::new(
        Style::Solid,
        "closed-captioning-slash",
        '\u{e135}',
        "\u{e135}",
    );
    /// `fa-solid fa-cloud`.
    pub const CLOUD: Icon = Icon::new(Style::Solid, "cloud", '\u{f0c2}', "\u{f0c2}");
    /// `fa-solid fa-cloud-arrow-down`.
    pub const CLOUD_ARROW_DOWN: Icon =
        Icon::new(Style::Solid, "cloud-arrow-down", '\u{f0ed}', "\u{f0ed}");
    /// `fa-solid fa-cloud-arrow-up`.
    pub const CLOUD_ARROW_UP: Icon =
        Icon::new(Style::Solid, "cloud-arrow-up", '\u{f0ee}', "\u{f0ee}");
    /// `fa-solid fa-cloud-bolt`.
    pub const CLOUD_BOLT: Icon = Icon::new(Style::Solid, "cloud-bolt", '\u{f76c}', "\u{f76c}");
    /// `fa-solid fa-cloud-download`.
    pub const CLOUD_DOWNLOAD: Icon =
        Icon::new(Style::Solid, "cloud-download", '\u{f0ed}', "\u{f0ed}");
    /// `fa-solid fa-cloud-download-alt`.
    pub const CLOUD_DOWNLOAD_ALT: Icon =
        Icon::new(Style::Solid, "cloud-download-alt", '\u{f0ed}', "\u{f0ed}");
    /// `fa-solid fa-cloud-meatball`.
    pub const CLOUD_MEATBALL: Icon =
        Icon::new(Style::Solid, "cloud-meatball", '\u{f73b}', "\u{f73b}");
    /// `fa-solid fa-cloud-moon`.
    pub const CLOUD_MOON: Icon = Icon::new(Style::Solid, "cloud-moon", '\u{f6c3}', "\u{f6c3}");
    /// `fa-solid fa-cloud-moon-rain`.
    pub const CLOUD_MOON_RAIN: Icon =
        Icon::new(Style::Solid, "cloud-moon-rain", '\u{f73c}', "\u{f73c}");
    /// `fa-solid fa-cloud-rain`.
    pub const CLOUD_RAIN: Icon = Icon::new(Style::Solid, "cloud-rain", '\u{f73d}', "\u{f73d}");
    /// `fa-solid fa-cloud-showers-heavy`.
    pub const CLOUD_SHOWERS_HEAVY: Icon =
        Icon::new(Style::Solid, "cloud-showers-heavy", '\u{f740}', "\u{f740}");
    /// `fa-solid fa-cloud-showers-water`.
    pub const CLOUD_SHOWERS_WATER: Icon =
        Icon::new(Style::Solid, "cloud-showers-water", '\u{e4e4}', "\u{e4e4}");
    /// `fa-solid fa-cloud-sun`.
    pub const CLOUD_SUN: Icon = Icon::new(Style::Solid, "cloud-sun", '\u{f6c4}', "\u{f6c4}");
    /// `fa-solid fa-cloud-sun-rain`.
    pub const CLOUD_SUN_RAIN: Icon =
        Icon::new(Style::Solid, "cloud-sun-rain", '\u{f743}', "\u{f743}");
    /// `fa-solid fa-cloud-upload`.
    pub const CLOUD_UPLOAD: Icon = Icon::new(Style::Solid, "cloud-upload", '\u{f0ee}', "\u{f0ee}");
    /// `fa-solid fa-cloud-upload-alt`.
    pub const CLOUD_UPLOAD_ALT: Icon =
        Icon::new(Style::Solid, "cloud-upload-alt", '\u{f0ee}', "\u{f0ee}");
    /// `fa-solid fa-clover`.
    pub const CLOVER: Icon = Icon::new(Style::Solid, "clover", '\u{e139}', "\u{e139}");
    /// `fa-solid fa-cny`.
    pub const CNY: Icon = Icon::new(Style::Solid, "cny", '\u{f157}', "\u{f157}");
    /// `fa-solid fa-cocktail`.
    pub const COCKTAIL: Icon = Icon::new(Style::Solid, "cocktail", '\u{f561}', "\u{f561}");
    /// `fa-solid fa-code`.
    pub const CODE: Icon = Icon::new(Style::Solid, "code", '\u{f121}', "\u{f121}");
    /// `fa-solid fa-code-branch`.
    pub const CODE_BRANCH: Icon = Icon::new(Style::Solid, "code-branch", '\u{f126}', "\u{f126}");
    /// `fa-solid fa-code-commit`.
    pub const CODE_COMMIT: Icon = Icon::new(Style::Solid, "code-commit", '\u{f386}', "\u{f386}");
    /// `fa-solid fa-code-compare`.
    pub const CODE_COMPARE: Icon = Icon::new(Style::Solid, "code-compare", '\u{e13a}', "\u{e13a}");
    /// `fa-solid fa-code-fork`.
    pub const CODE_FORK: Icon = Icon::new(Style::Solid, "code-fork", '\u{e13b}', "\u{e13b}");
    /// `fa-solid fa-code-merge`.
    pub const CODE_MERGE: Icon = Icon::new(Style::Solid, "code-merge", '\u{f387}', "\u{f387}");
    /// `fa-solid fa-code-pull-request`.
    pub const CODE_PULL_REQUEST: Icon =
        Icon::new(Style::Solid, "code-pull-request", '\u{e13c}', "\u{e13c}");
    /// `fa-solid fa-coffee`.
    pub const COFFEE: Icon = Icon::new(Style::Solid, "coffee", '\u{f0f4}', "\u{f0f4}");
    /// `fa-solid fa-cog`.
    pub const COG: Icon = Icon::new(Style::Solid, "cog", '\u{f013}', "\u{f013}");
    /// `fa-solid fa-cogs`.
    pub const COGS: Icon = Icon::new(Style::Solid, "cogs", '\u{f085}', "\u{f085}");
    /// `fa-solid fa-coins`.
    pub const COINS: Icon = Icon::new(Style::Solid, "coins", '\u{f51e}', "\u{f51e}");
    /// `fa-solid fa-colon-sign`.
    pub const COLON_SIGN: Icon = Icon::new(Style::Solid, "colon-sign", '\u{e140}', "\u{e140}");
    /// `fa-solid fa-columns`.
    pub const COLUMNS: Icon = Icon::new(Style::Solid, "columns", '\u{f0db}', "\u{f0db}");
    /// `fa-solid fa-comment`.
    pub const COMMENT: Icon = Icon::new(Style::Solid, "comment", '\u{f075}', "\u{f075}");
    /// `fa-solid fa-comment-alt`.
    pub const COMMENT_ALT: Icon = Icon::new(Style::Solid, "comment-alt", '\u{f27a}', "\u{f27a}");
    /// `fa-solid fa-comment-dollar`.
    pub const COMMENT_DOLLAR: Icon =
        Icon::new(Style::Solid, "comment-dollar", '\u{f651}', "\u{f651}");
    /// `fa-solid fa-comment-dots`.
    pub const COMMENT_DOTS: Icon = Icon::new(Style::Solid, "comment-dots", '\u{f4ad}', "\u{f4ad}");
    /// `fa-solid fa-comment-medical`.
    pub const COMMENT_MEDICAL: Icon =
        Icon::new(Style::Solid, "comment-medical", '\u{f7f5}', "\u{f7f5}");
    /// `fa-solid fa-comment-nodes`.
    pub const COMMENT_NODES: Icon =
        Icon::new(Style::Solid, "comment-nodes", '\u{e696}', "\u{e696}");
    /// `fa-solid fa-comment-slash`.
    pub const COMMENT_SLASH: Icon =
        Icon::new(Style::Solid, "comment-slash", '\u{f4b3}', "\u{f4b3}");
    /// `fa-solid fa-comment-sms`.
    pub const COMMENT_SMS: Icon = Icon::new(Style::Solid, "comment-sms", '\u{f7cd}', "\u{f7cd}");
    /// `fa-solid fa-commenting`.
    pub const COMMENTING: Icon = Icon::new(Style::Solid, "commenting", '\u{f4ad}', "\u{f4ad}");
    /// `fa-solid fa-comments`.
    pub const COMMENTS: Icon = Icon::new(Style::Solid, "comments", '\u{f086}', "\u{f086}");
    /// `fa-solid fa-comments-dollar`.
    pub const COMMENTS_DOLLAR: Icon =
        Icon::new(Style::Solid, "comments-dollar", '\u{f653}', "\u{f653}");
    /// `fa-solid fa-compact-disc`.
    pub const COMPACT_DISC: Icon = Icon::new(Style::Solid, "compact-disc", '\u{f51f}', "\u{f51f}");
    /// `fa-solid fa-compass`.
    pub const COMPASS: Icon = Icon::new(Style::Solid, "compass", '\u{f14e}', "\u{f14e}");
    /// `fa-solid fa-compass-drafting`.
    pub const COMPASS_DRAFTING: Icon =
        Icon::new(Style::Solid, "compass-drafting", '\u{f568}', "\u{f568}");
    /// `fa-solid fa-compress`.
    pub const COMPRESS: Icon = Icon::new(Style::Solid, "compress", '\u{f066}', "\u{f066}");
    /// `fa-solid fa-compress-alt`.
    pub const COMPRESS_ALT: Icon = Icon::new(Style::Solid, "compress-alt", '\u{f422}', "\u{f422}");
    /// `fa-solid fa-compress-arrows-alt`.
    pub const COMPRESS_ARROWS_ALT: Icon =
        Icon::new(Style::Solid, "compress-arrows-alt", '\u{f78c}', "\u{f78c}");
    /// `fa-solid fa-computer`.
    pub const COMPUTER: Icon = Icon::new(Style::Solid, "computer", '\u{e4e5}', "\u{e4e5}");
    /// `fa-solid fa-computer-mouse`.
    pub const COMPUTER_MOUSE: Icon =
        Icon::new(Style::Solid, "computer-mouse", '\u{f8cc}', "\u{f8cc}");
    /// `fa-solid fa-concierge-bell`.
    pub const CONCIERGE_BELL: Icon =
        Icon::new(Style::Solid, "concierge-bell", '\u{f562}', "\u{f562}");
    /// `fa-solid fa-contact-book`.
    pub const CONTACT_BOOK: Icon = Icon::new(Style::Solid, "contact-book", '\u{f2b9}', "\u{f2b9}");
    /// `fa-solid fa-contact-card`.
    pub const CONTACT_CARD: Icon = Icon::new(Style::Solid, "contact-card", '\u{f2bb}', "\u{f2bb}");
    /// `fa-solid fa-cookie`.
    pub const COOKIE: Icon = Icon::new(Style::Solid, "cookie", '\u{f563}', "\u{f563}");
    /// `fa-solid fa-cookie-bite`.
    pub const COOKIE_BITE: Icon = Icon::new(Style::Solid, "cookie-bite", '\u{f564}', "\u{f564}");
    /// `fa-solid fa-copy`.
    pub const COPY: Icon = Icon::new(Style::Solid, "copy", '\u{f0c5}', "\u{f0c5}");
    /// `fa-solid fa-copyright`.
    pub const COPYRIGHT: Icon = Icon::new(Style::Solid, "copyright", '\u{f1f9}', "\u{f1f9}");
    /// `fa-solid fa-couch`.
    pub const COUCH: Icon = Icon::new(Style::Solid, "couch", '\u{f4b8}', "\u{f4b8}");
    /// `fa-solid fa-cow`.
    pub const COW: Icon = Icon::new(Style::Solid, "cow", '\u{f6c8}', "\u{f6c8}");
    /// `fa-solid fa-credit-card`.
    pub const CREDIT_CARD: Icon = Icon::new(Style::Solid, "credit-card", '\u{f09d}', "\u{f09d}");
    /// `fa-solid fa-credit-card-alt`.
    pub const CREDIT_CARD_ALT: Icon =
        Icon::new(Style::Solid, "credit-card-alt", '\u{f09d}', "\u{f09d}");
    /// `fa-solid fa-crop`.
    pub const CROP: Icon = Icon::new(Style::Solid, "crop", '\u{f125}', "\u{f125}");
    /// `fa-solid fa-crop-alt`.
    pub const CROP_ALT: Icon = Icon::new(Style::Solid, "crop-alt", '\u{f565}', "\u{f565}");
    /// `fa-solid fa-crop-simple`.
    pub const CROP_SIMPLE: Icon = Icon::new(Style::Solid, "crop-simple", '\u{f565}', "\u{f565}");
    /// `fa-solid fa-cross`.
    pub const CROSS: Icon = Icon::new(Style::Solid, "cross", '\u{f654}', "\u{f654}");
    /// `fa-solid fa-crosshairs`.
    pub const CROSSHAIRS: Icon = Icon::new(Style::Solid, "crosshairs", '\u{f05b}', "\u{f05b}");
    /// `fa-solid fa-crow`.
    pub const CROW: Icon = Icon::new(Style::Solid, "crow", '\u{f520}', "\u{f520}");
    /// `fa-solid fa-crown`.
    pub const CROWN: Icon = Icon::new(Style::Solid, "crown", '\u{f521}', "\u{f521}");
    /// `fa-solid fa-crutch`.
    pub const CRUTCH: Icon = Icon::new(Style::Solid, "crutch", '\u{f7f7}', "\u{f7f7}");
    /// `fa-solid fa-cruzeiro-sign`.
    pub const CRUZEIRO_SIGN: Icon =
        Icon::new(Style::Solid, "cruzeiro-sign", '\u{e152}', "\u{e152}");
    /// `fa-solid fa-cube`.
    pub const CUBE: Icon = Icon::new(Style::Solid, "cube", '\u{f1b2}', "\u{f1b2}");
    /// `fa-solid fa-cubes`.
    pub const CUBES: Icon = Icon::new(Style::Solid, "cubes", '\u{f1b3}', "\u{f1b3}");
    /// `fa-solid fa-cubes-stacked`.
    pub const CUBES_STACKED: Icon =
        Icon::new(Style::Solid, "cubes-stacked", '\u{e4e6}', "\u{e4e6}");
    /// `fa-solid fa-cut`.
    pub const CUT: Icon = Icon::new(Style::Solid, "cut", '\u{f0c4}', "\u{f0c4}");
    /// `fa-solid fa-cutlery`.
    pub const CUTLERY: Icon = Icon::new(Style::Solid, "cutlery", '\u{f2e7}', "\u{f2e7}");
    /// `fa-solid fa-d`.
    pub const D: Icon = Icon::new(Style::Solid, "d", '\u{44}', "\u{44}");
    /// `fa-solid fa-dashboard`.
    pub const DASHBOARD: Icon = Icon::new(Style::Solid, "dashboard", '\u{f624}', "\u{f624}");
    /// `fa-solid fa-database`.
    pub const DATABASE: Icon = Icon::new(Style::Solid, "database", '\u{f1c0}', "\u{f1c0}");
    /// `fa-solid fa-deaf`.
    pub const DEAF: Icon = Icon::new(Style::Solid, "deaf", '\u{f2a4}', "\u{f2a4}");
    /// `fa-solid fa-deafness`.
    pub const DEAFNESS: Icon = Icon::new(Style::Solid, "deafness", '\u{f2a4}', "\u{f2a4}");
    /// `fa-solid fa-dedent`.
    pub const DEDENT: Icon = Icon::new(Style::Solid, "dedent", '\u{f03b}', "\u{f03b}");
    /// `fa-solid fa-delete-left`.
    pub const DELETE_LEFT: Icon = Icon::new(Style::Solid, "delete-left", '\u{f55a}', "\u{f55a}");
    /// `fa-solid fa-democrat`.
    pub const DEMOCRAT: Icon = Icon::new(Style::Solid, "democrat", '\u{f747}', "\u{f747}");
    /// `fa-solid fa-desktop`.
    pub const DESKTOP: Icon = Icon::new(Style::Solid, "desktop", '\u{f390}', "\u{f390}");
    /// `fa-solid fa-desktop-alt`.
    pub const DESKTOP_ALT: Icon = Icon::new(Style::Solid, "desktop-alt", '\u{f390}', "\u{f390}");
    /// `fa-solid fa-dharmachakra`.
    pub const DHARMACHAKRA: Icon = Icon::new(Style::Solid, "dharmachakra", '\u{f655}', "\u{f655}");
    /// `fa-solid fa-diagnoses`.
    pub const DIAGNOSES: Icon = Icon::new(Style::Solid, "diagnoses", '\u{f470}', "\u{f470}");
    /// `fa-solid fa-diagram-next`.
    pub const DIAGRAM_NEXT: Icon = Icon::new(Style::Solid, "diagram-next", '\u{e476}', "\u{e476}");
    /// `fa-solid fa-diagram-predecessor`.
    pub const DIAGRAM_PREDECESSOR: Icon =
        Icon::new(Style::Solid, "diagram-predecessor", '\u{e477}', "\u{e477}");
    /// `fa-solid fa-diagram-project`.
    pub const DIAGRAM_PROJECT: Icon =
        Icon::new(Style::Solid, "diagram-project", '\u{f542}', "\u{f542}");
    /// `fa-solid fa-diagram-successor`.
    pub const DIAGRAM_SUCCESSOR: Icon =
        Icon::new(Style::Solid, "diagram-successor", '\u{e47a}', "\u{e47a}");
    /// `fa-solid fa-diamond`.
    pub const DIAMOND: Icon = Icon::new(Style::Solid, "diamond", '\u{f219}', "\u{f219}");
    /// `fa-solid fa-diamond-turn-right`.
    pub const DIAMOND_TURN_RIGHT: Icon =
        Icon::new(Style::Solid, "diamond-turn-right", '\u{f5eb}', "\u{f5eb}");
    /// `fa-solid fa-dice`.
    pub const DICE: Icon = Icon::new(Style::Solid, "dice", '\u{f522}', "\u{f522}");
    /// `fa-solid fa-dice-d20`.
    pub const DICE_D20: Icon = Icon::new(Style::Solid, "dice-d20", '\u{f6cf}', "\u{f6cf}");
    /// `fa-solid fa-dice-d6`.
    pub const DICE_D6: Icon = Icon::new(Style::Solid, "dice-d6", '\u{f6d1}', "\u{f6d1}");
    /// `fa-solid fa-dice-five`.
    pub const DICE_FIVE: Icon = Icon::new(Style::Solid, "dice-five", '\u{f523}', "\u{f523}");
    /// `fa-solid fa-dice-four`.
    pub const DICE_FOUR: Icon = Icon::new(Style::Solid, "dice-four", '\u{f524}', "\u{f524}");
    /// `fa-solid fa-dice-one`.
    pub const DICE_ONE: Icon = Icon::new(Style::Solid, "dice-one", '\u{f525}', "\u{f525}");
    /// `fa-solid fa-dice-six`.
    pub const DICE_SIX: Icon = Icon::new(Style::Solid, "dice-six", '\u{f526}', "\u{f526}");
    /// `fa-solid fa-dice-three`.
    pub const DICE_THREE: Icon = Icon::new(Style::Solid, "dice-three", '\u{f527}', "\u{f527}");
    /// `fa-solid fa-dice-two`.
    pub const DICE_TWO: Icon = Icon::new(Style::Solid, "dice-two", '\u{f528}', "\u{f528}");
    /// `fa-solid fa-digging`.
    pub const DIGGING: Icon = Icon::new(Style::Solid, "digging", '\u{f85e}', "\u{f85e}");
    /// `fa-solid fa-digital-tachograph`.
    pub const DIGITAL_TACHOGRAPH: Icon =
        Icon::new(Style::Solid, "digital-tachograph", '\u{f566}', "\u{f566}");
    /// `fa-solid fa-directions`.
    pub const DIRECTIONS: Icon = Icon::new(Style::Solid, "directions", '\u{f5eb}', "\u{f5eb}");
    /// `fa-solid fa-disease`.
    pub const DISEASE: Icon = Icon::new(Style::Solid, "disease", '\u{f7fa}', "\u{f7fa}");
    /// `fa-solid fa-display`.
    pub const DISPLAY: Icon = Icon::new(Style::Solid, "display", '\u{e163}', "\u{e163}");
    /// `fa-solid fa-divide`.
    pub const DIVIDE: Icon = Icon::new(Style::Solid, "divide", '\u{f529}', "\u{f529}");
    /// `fa-solid fa-dizzy`.
    pub const DIZZY: Icon = Icon::new(Style::Solid, "dizzy", '\u{f567}', "\u{f567}");
    /// `fa-solid fa-dna`.
    pub const DNA: Icon = Icon::new(Style::Solid, "dna", '\u{f471}', "\u{f471}");
    /// `fa-solid fa-dog`.
    pub const DOG: Icon = Icon::new(Style::Solid, "dog", '\u{f6d3}', "\u{f6d3}");
    /// `fa-solid fa-dollar`.
    pub const DOLLAR: Icon = Icon::new(Style::Solid, "dollar", '\u{24}', "\u{24}");
    /// `fa-solid fa-dollar-sign`.
    pub const DOLLAR_SIGN: Icon = Icon::new(Style::Solid, "dollar-sign", '\u{24}', "\u{24}");
    /// `fa-solid fa-dolly`.
    pub const DOLLY: Icon = Icon::new(Style::Solid, "dolly", '\u{f472}', "\u{f472}");
    /// `fa-solid fa-dolly-box`.
    pub const DOLLY_BOX: Icon = Icon::new(Style::Solid, "dolly-box", '\u{f472}', "\u{f472}");
    /// `fa-solid fa-dolly-flatbed`.
    pub const DOLLY_FLATBED: Icon =
        Icon::new(Style::Solid, "dolly-flatbed", '\u{f474}', "\u{f474}");
    /// `fa-solid fa-donate`.
    pub const DONATE: Icon = Icon::new(Style::Solid, "donate", '\u{f4b9}', "\u{f4b9}");
    /// `fa-solid fa-dong-sign`.
    pub const DONG_SIGN: Icon = Icon::new(Style::Solid, "dong-sign", '\u{e169}', "\u{e169}");
    /// `fa-solid fa-door-closed`.
    pub const DOOR_CLOSED: Icon = Icon::new(Style::Solid, "door-closed", '\u{f52a}', "\u{f52a}");
    /// `fa-solid fa-door-open`.
    pub const DOOR_OPEN: Icon = Icon::new(Style::Solid, "door-open", '\u{f52b}', "\u{f52b}");
    /// `fa-solid fa-dot-circle`.
    pub const DOT_CIRCLE: Icon = Icon::new(Style::Solid, "dot-circle", '\u{f192}', "\u{f192}");
    /// `fa-solid fa-dove`.
    pub const DOVE: Icon = Icon::new(Style::Solid, "dove", '\u{f4ba}', "\u{f4ba}");
    /// `fa-solid fa-down-left-and-up-right-to-center`.
    pub const DOWN_LEFT_AND_UP_RIGHT_TO_CENTER: Icon = Icon::new(
        Style::Solid,
        "down-left-and-up-right-to-center",
        '\u{f422}',
        "\u{f422}",
    );
    /// `fa-solid fa-down-long`.
    pub const DOWN_LONG: Icon = Icon::new(Style::Solid, "down-long", '\u{f309}', "\u{f309}");
    /// `fa-solid fa-download`.
    pub const DOWNLOAD: Icon = Icon::new(Style::Solid, "download", '\u{f019}', "\u{f019}");
    /// `fa-solid fa-drafting-compass`.
    pub const DRAFTING_COMPASS: Icon =
        Icon::new(Style::Solid, "drafting-compass", '\u{f568}', "\u{f568}");
    /// `fa-solid fa-dragon`.
    pub const DRAGON: Icon = Icon::new(Style::Solid, "dragon", '\u{f6d5}', "\u{f6d5}");
    /// `fa-solid fa-draw-polygon`.
    pub const DRAW_POLYGON: Icon = Icon::new(Style::Solid, "draw-polygon", '\u{f5ee}', "\u{f5ee}");
    /// `fa-solid fa-drivers-license`.
    pub const DRIVERS_LICENSE: Icon =
        Icon::new(Style::Solid, "drivers-license", '\u{f2c2}', "\u{f2c2}");
    /// `fa-solid fa-droplet`.
    pub const DROPLET: Icon = Icon::new(Style::Solid, "droplet", '\u{f043}', "\u{f043}");
    /// `fa-solid fa-droplet-slash`.
    pub const DROPLET_SLASH: Icon =
        Icon::new(Style::Solid, "droplet-slash", '\u{f5c7}', "\u{f5c7}");
    /// `fa-solid fa-drum`.
    pub const DRUM: Icon = Icon::new(Style::Solid, "drum", '\u{f569}', "\u{f569}");
    /// `fa-solid fa-drum-steelpan`.
    pub const DRUM_STEELPAN: Icon =
        Icon::new(Style::Solid, "drum-steelpan", '\u{f56a}', "\u{f56a}");
    /// `fa-solid fa-drumstick-bite`.
    pub const DRUMSTICK_BITE: Icon =
        Icon::new(Style::Solid, "drumstick-bite", '\u{f6d7}', "\u{f6d7}");
    /// `fa-solid fa-dumbbell`.
    pub const DUMBBELL: Icon = Icon::new(Style::Solid, "dumbbell", '\u{f44b}', "\u{f44b}");
    /// `fa-solid fa-dumpster`.
    pub const DUMPSTER: Icon = Icon::new(Style::Solid, "dumpster", '\u{f793}', "\u{f793}");
    /// `fa-solid fa-dumpster-fire`.
    pub const DUMPSTER_FIRE: Icon =
        Icon::new(Style::Solid, "dumpster-fire", '\u{f794}', "\u{f794}");
    /// `fa-solid fa-dungeon`.
    pub const DUNGEON: Icon = Icon::new(Style::Solid, "dungeon", '\u{f6d9}', "\u{f6d9}");
    /// `fa-solid fa-e`.
    pub const E: Icon = Icon::new(Style::Solid, "e", '\u{45}', "\u{45}");
    /// `fa-solid fa-ear-deaf`.
    pub const EAR_DEAF: Icon = Icon::new(Style::Solid, "ear-deaf", '\u{f2a4}', "\u{f2a4}");
    /// `fa-solid fa-ear-listen`.
    pub const EAR_LISTEN: Icon = Icon::new(Style::Solid, "ear-listen", '\u{f2a2}', "\u{f2a2}");
    /// `fa-solid fa-earth`.
    pub const EARTH: Icon = Icon::new(Style::Solid, "earth", '\u{f57d}', "\u{f57d}");
    /// `fa-solid fa-earth-africa`.
    pub const EARTH_AFRICA: Icon = Icon::new(Style::Solid, "earth-africa", '\u{f57c}', "\u{f57c}");
    /// `fa-solid fa-earth-america`.
    pub const EARTH_AMERICA: Icon =
        Icon::new(Style::Solid, "earth-america", '\u{f57d}', "\u{f57d}");
    /// `fa-solid fa-earth-americas`.
    pub const EARTH_AMERICAS: Icon =
        Icon::new(Style::Solid, "earth-americas", '\u{f57d}', "\u{f57d}");
    /// `fa-solid fa-earth-asia`.
    pub const EARTH_ASIA: Icon = Icon::new(Style::Solid, "earth-asia", '\u{f57e}', "\u{f57e}");
    /// `fa-solid fa-earth-europe`.
    pub const EARTH_EUROPE: Icon = Icon::new(Style::Solid, "earth-europe", '\u{f7a2}', "\u{f7a2}");
    /// `fa-solid fa-earth-oceania`.
    pub const EARTH_OCEANIA: Icon =
        Icon::new(Style::Solid, "earth-oceania", '\u{e47b}', "\u{e47b}");
    /// `fa-solid fa-edit`.
    pub const EDIT: Icon = Icon::new(Style::Solid, "edit", '\u{f044}', "\u{f044}");
    /// `fa-solid fa-egg`.
    pub const EGG: Icon = Icon::new(Style::Solid, "egg", '\u{f7fb}', "\u{f7fb}");
    /// `fa-solid fa-eject`.
    pub const EJECT: Icon = Icon::new(Style::Solid, "eject", '\u{f052}', "\u{f052}");
    /// `fa-solid fa-elevator`.
    pub const ELEVATOR: Icon = Icon::new(Style::Solid, "elevator", '\u{e16d}', "\u{e16d}");
    /// `fa-solid fa-ellipsis`.
    pub const ELLIPSIS: Icon = Icon::new(Style::Solid, "ellipsis", '\u{f141}', "\u{f141}");
    /// `fa-solid fa-ellipsis-h`.
    pub const ELLIPSIS_H: Icon = Icon::new(Style::Solid, "ellipsis-h", '\u{f141}', "\u{f141}");
    /// `fa-solid fa-ellipsis-v`.
    pub const ELLIPSIS_V: Icon = Icon::new(Style::Solid, "ellipsis-v", '\u{f142}', "\u{f142}");
    /// `fa-solid fa-ellipsis-vertical`.
    pub const ELLIPSIS_VERTICAL: Icon =
        Icon::new(Style::Solid, "ellipsis-vertical", '\u{f142}', "\u{f142}");
    /// `fa-solid fa-envelope`.
    pub const ENVELOPE: Icon = Icon::new(Style::Solid, "envelope", '\u{f0e0}', "\u{f0e0}");
    /// `fa-solid fa-envelope-circle-check`.
    pub const ENVELOPE_CIRCLE_CHECK: Icon = Icon::new(
        Style::Solid,
        "envelope-circle-check",
        '\u{e4e8}',
        "\u{e4e8}",
    );
    /// `fa-solid fa-envelope-open`.
    pub const ENVELOPE_OPEN: Icon =
        Icon::new(Style::Solid, "envelope-open", '\u{f2b6}', "\u{f2b6}");
    /// `fa-solid fa-envelope-open-text`.
    pub const ENVELOPE_OPEN_TEXT: Icon =
        Icon::new(Style::Solid, "envelope-open-text", '\u{f658}', "\u{f658}");
    /// `fa-solid fa-envelope-square`.
    pub const ENVELOPE_SQUARE: Icon =
        Icon::new(Style::Solid, "envelope-square", '\u{f199}', "\u{f199}");
    /// `fa-solid fa-envelopes-bulk`.
    pub const ENVELOPES_BULK: Icon =
        Icon::new(Style::Solid, "envelopes-bulk", '\u{f674}', "\u{f674}");
    /// `fa-solid fa-equals`.
    pub const EQUALS: Icon = Icon::new(Style::Solid, "equals", '\u{3d}', "\u{3d}");
    /// `fa-solid fa-eraser`.
    pub const ERASER: Icon = Icon::new(Style::Solid, "eraser", '\u{f12d}', "\u{f12d}");
    /// `fa-solid fa-ethernet`.
    pub const ETHERNET: Icon = Icon::new(Style::Solid, "ethernet", '\u{f796}', "\u{f796}");
    /// `fa-solid fa-eur`.
    pub const EUR: Icon = Icon::new(Style::Solid, "eur", '\u{f153}', "\u{f153}");
    /// `fa-solid fa-euro`.
    pub const EURO: Icon = Icon::new(Style::Solid, "euro", '\u{f153}', "\u{f153}");
    /// `fa-solid fa-euro-sign`.
    pub const EURO_SIGN: Icon = Icon::new(Style::Solid, "euro-sign", '\u{f153}', "\u{f153}");
    /// `fa-solid fa-exchange`.
    pub const EXCHANGE: Icon = Icon::new(Style::Solid, "exchange", '\u{f0ec}', "\u{f0ec}");
    /// `fa-solid fa-exchange-alt`.
    pub const EXCHANGE_ALT: Icon = Icon::new(Style::Solid, "exchange-alt", '\u{f362}', "\u{f362}");
    /// `fa-solid fa-exclamation`.
    pub const EXCLAMATION: Icon = Icon::new(Style::Solid, "exclamation", '\u{21}', "\u{21}");
    /// `fa-solid fa-exclamation-circle`.
    pub const EXCLAMATION_CIRCLE: Icon =
        Icon::new(Style::Solid, "exclamation-circle", '\u{f06a}', "\u{f06a}");
    /// `fa-solid fa-exclamation-triangle`.
    pub const EXCLAMATION_TRIANGLE: Icon =
        Icon::new(Style::Solid, "exclamation-triangle", '\u{f071}', "\u{f071}");
    /// `fa-solid fa-expand`.
    pub const EXPAND: Icon = Icon::new(Style::Solid, "expand", '\u{f065}', "\u{f065}");
    /// `fa-solid fa-expand-alt`.
    pub const EXPAND_ALT: Icon = Icon::new(Style::Solid, "expand-alt", '\u{f424}', "\u{f424}");
    /// `fa-solid fa-expand-arrows-alt`.
    pub const EXPAND_ARROWS_ALT: Icon =
        Icon::new(Style::Solid, "expand-arrows-alt", '\u{f31e}', "\u{f31e}");
    /// `fa-solid fa-explosion`.
    pub const EXPLOSION: Icon = Icon::new(Style::Solid, "explosion", '\u{e4e9}', "\u{e4e9}");
    /// `fa-solid fa-external-link`.
    pub const EXTERNAL_LINK: Icon =
        Icon::new(Style::Solid, "external-link", '\u{f08e}', "\u{f08e}");
    /// `fa-solid fa-external-link-alt`.
    pub const EXTERNAL_LINK_ALT: Icon =
        Icon::new(Style::Solid, "external-link-alt", '\u{f35d}', "\u{f35d}");
    /// `fa-solid fa-external-link-square`.
    pub const EXTERNAL_LINK_SQUARE: Icon =
        Icon::new(Style::Solid, "external-link-square", '\u{f14c}', "\u{f14c}");
    /// `fa-solid fa-external-link-square-alt`.
    pub const EXTERNAL_LINK_SQUARE_ALT: Icon = Icon::new(
        Style::Solid,
        "external-link-square-alt",
        '\u{f360}',
        "\u{f360}",
    );
    /// `fa-solid fa-eye`.
    pub const EYE: Icon = Icon::new(Style::Solid, "eye", '\u{f06e}', "\u{f06e}");
    /// `fa-solid fa-eye-dropper`.
    pub const EYE_DROPPER: Icon = Icon::new(Style::Solid, "eye-dropper", '\u{f1fb}', "\u{f1fb}");
    /// `fa-solid fa-eye-dropper-empty`.
    pub const EYE_DROPPER_EMPTY: Icon =
        Icon::new(Style::Solid, "eye-dropper-empty", '\u{f1fb}', "\u{f1fb}");
    /// `fa-solid fa-eye-low-vision`.
    pub const EYE_LOW_VISION: Icon =
        Icon::new(Style::Solid, "eye-low-vision", '\u{f2a8}', "\u{f2a8}");
    /// `fa-solid fa-eye-slash`.
    pub const EYE_SLASH: Icon = Icon::new(Style::Solid, "eye-slash", '\u{f070}', "\u{f070}");
    /// `fa-solid fa-eyedropper`.
    pub const EYEDROPPER: Icon = Icon::new(Style::Solid, "eyedropper", '\u{f1fb}', "\u{f1fb}");
    /// `fa-solid fa-f`.
    pub const F: Icon = Icon::new(Style::Solid, "f", '\u{46}', "\u{46}");
    /// `fa-solid fa-face-angry`.
    pub const FACE_ANGRY: Icon = Icon::new(Style::Solid, "face-angry", '\u{f556}', "\u{f556}");
    /// `fa-solid fa-face-dizzy`.
    pub const FACE_DIZZY: Icon = Icon::new(Style::Solid, "face-dizzy", '\u{f567}', "\u{f567}");
    /// `fa-solid fa-face-flushed`.
    pub const FACE_FLUSHED: Icon = Icon::new(Style::Solid, "face-flushed", '\u{f579}', "\u{f579}");
    /// `fa-solid fa-face-frown`.
    pub const FACE_FROWN: Icon = Icon::new(Style::Solid, "face-frown", '\u{f119}', "\u{f119}");
    /// `fa-solid fa-face-frown-open`.
    pub const FACE_FROWN_OPEN: Icon =
        Icon::new(Style::Solid, "face-frown-open", '\u{f57a}', "\u{f57a}");
    /// `fa-solid fa-face-grimace`.
    pub const FACE_GRIMACE: Icon = Icon::new(Style::Solid, "face-grimace", '\u{f57f}', "\u{f57f}");
    /// `fa-solid fa-face-grin`.
    pub const FACE_GRIN: Icon = Icon::new(Style::Solid, "face-grin", '\u{f580}', "\u{f580}");
    /// `fa-solid fa-face-grin-beam`.
    pub const FACE_GRIN_BEAM: Icon =
        Icon::new(Style::Solid, "face-grin-beam", '\u{f582}', "\u{f582}");
    /// `fa-solid fa-face-grin-beam-sweat`.
    pub const FACE_GRIN_BEAM_SWEAT: Icon =
        Icon::new(Style::Solid, "face-grin-beam-sweat", '\u{f583}', "\u{f583}");
    /// `fa-solid fa-face-grin-hearts`.
    pub const FACE_GRIN_HEARTS: Icon =
        Icon::new(Style::Solid, "face-grin-hearts", '\u{f584}', "\u{f584}");
    /// `fa-solid fa-face-grin-squint`.
    pub const FACE_GRIN_SQUINT: Icon =
        Icon::new(Style::Solid, "face-grin-squint", '\u{f585}', "\u{f585}");
    /// `fa-solid fa-face-grin-squint-tears`.
    pub const FACE_GRIN_SQUINT_TEARS: Icon = Icon::new(
        Style::Solid,
        "face-grin-squint-tears",
        '\u{f586}',
        "\u{f586}",
    );
    /// `fa-solid fa-face-grin-stars`.
    pub const FACE_GRIN_STARS: Icon =
        Icon::new(Style::Solid, "face-grin-stars", '\u{f587}', "\u{f587}");
    /// `fa-solid fa-face-grin-tears`.
    pub const FACE_GRIN_TEARS: Icon =
        Icon::new(Style::Solid, "face-grin-tears", '\u{f588}', "\u{f588}");
    /// `fa-solid fa-face-grin-tongue`.
    pub const FACE_GRIN_TONGUE: Icon =
        Icon::new(Style::Solid, "face-grin-tongue", '\u{f589}', "\u{f589}");
    /// `fa-solid fa-face-grin-tongue-squint`.
    pub const FACE_GRIN_TONGUE_SQUINT: Icon = Icon::new(
        Style::Solid,
        "face-grin-tongue-squint",
        '\u{f58a}',
        "\u{f58a}",
    );
    /// `fa-solid fa-face-grin-tongue-wink`.
    pub const FACE_GRIN_TONGUE_WINK: Icon = Icon::new(
        Style::Solid,
        "face-grin-tongue-wink",
        '\u{f58b}',
        "\u{f58b}",
    );
    /// `fa-solid fa-face-grin-wide`.
    pub const FACE_GRIN_WIDE: Icon =
        Icon::new(Style::Solid, "face-grin-wide", '\u{f581}', "\u{f581}");
    /// `fa-solid fa-face-grin-wink`.
    pub const FACE_GRIN_WINK: Icon =
        Icon::new(Style::Solid, "face-grin-wink", '\u{f58c}', "\u{f58c}");
    /// `fa-solid fa-face-kiss`.
    pub const FACE_KISS: Icon = Icon::new(Style::Solid, "face-kiss", '\u{f596}', "\u{f596}");
    /// `fa-solid fa-face-kiss-beam`.
    pub const FACE_KISS_BEAM: Icon =
        Icon::new(Style::Solid, "face-kiss-beam", '\u{f597}', "\u{f597}");
    /// `fa-solid fa-face-kiss-wink-heart`.
    pub const FACE_KISS_WINK_HEART: Icon =
        Icon::new(Style::Solid, "face-kiss-wink-heart", '\u{f598}', "\u{f598}");
    /// `fa-solid fa-face-laugh`.
    pub const FACE_LAUGH: Icon = Icon::new(Style::Solid, "face-laugh", '\u{f599}', "\u{f599}");
    /// `fa-solid fa-face-laugh-beam`.
    pub const FACE_LAUGH_BEAM: Icon =
        Icon::new(Style::Solid, "face-laugh-beam", '\u{f59a}', "\u{f59a}");
    /// `fa-solid fa-face-laugh-squint`.
    pub const FACE_LAUGH_SQUINT: Icon =
        Icon::new(Style::Solid, "face-laugh-squint", '\u{f59b}', "\u{f59b}");
    /// `fa-solid fa-face-laugh-wink`.
    pub const FACE_LAUGH_WINK: Icon =
        Icon::new(Style::Solid, "face-laugh-wink", '\u{f59c}', "\u{f59c}");
    /// `fa-solid fa-face-meh`.
    pub const FACE_MEH: Icon = Icon::new(Style::Solid, "face-meh", '\u{f11a}', "\u{f11a}");
    /// `fa-solid fa-face-meh-blank`.
    pub const FACE_MEH_BLANK: Icon =
        Icon::new(Style::Solid, "face-meh-blank", '\u{f5a4}', "\u{f5a4}");
    /// `fa-solid fa-face-rolling-eyes`.
    pub const FACE_ROLLING_EYES: Icon =
        Icon::new(Style::Solid, "face-rolling-eyes", '\u{f5a5}', "\u{f5a5}");
    /// `fa-solid fa-face-sad-cry`.
    pub const FACE_SAD_CRY: Icon = Icon::new(Style::Solid, "face-sad-cry", '\u{f5b3}', "\u{f5b3}");
    /// `fa-solid fa-face-sad-tear`.
    pub const FACE_SAD_TEAR: Icon =
        Icon::new(Style::Solid, "face-sad-tear", '\u{f5b4}', "\u{f5b4}");
    /// `fa-solid fa-face-smile`.
    pub const FACE_SMILE: Icon = Icon::new(Style::Solid, "face-smile", '\u{f118}', "\u{f118}");
    /// `fa-solid fa-face-smile-beam`.
    pub const FACE_SMILE_BEAM: Icon =
        Icon::new(Style::Solid, "face-smile-beam", '\u{f5b8}', "\u{f5b8}");
    /// `fa-solid fa-face-smile-wink`.
    pub const FACE_SMILE_WINK: Icon =
        Icon::new(Style::Solid, "face-smile-wink", '\u{f4da}', "\u{f4da}");
    /// `fa-solid fa-face-surprise`.
    pub const FACE_SURPRISE: Icon =
        Icon::new(Style::Solid, "face-surprise", '\u{f5c2}', "\u{f5c2}");
    /// `fa-solid fa-face-tired`.
    pub const FACE_TIRED: Icon = Icon::new(Style::Solid, "face-tired", '\u{f5c8}', "\u{f5c8}");
    /// `fa-solid fa-fan`.
    pub const FAN: Icon = Icon::new(Style::Solid, "fan", '\u{f863}', "\u{f863}");
    /// `fa-solid fa-fast-backward`.
    pub const FAST_BACKWARD: Icon =
        Icon::new(Style::Solid, "fast-backward", '\u{f049}', "\u{f049}");
    /// `fa-solid fa-fast-forward`.
    pub const FAST_FORWARD: Icon = Icon::new(Style::Solid, "fast-forward", '\u{f050}', "\u{f050}");
    /// `fa-solid fa-faucet`.
    pub const FAUCET: Icon = Icon::new(Style::Solid, "faucet", '\u{e005}', "\u{e005}");
    /// `fa-solid fa-faucet-drip`.
    pub const FAUCET_DRIP: Icon = Icon::new(Style::Solid, "faucet-drip", '\u{e006}', "\u{e006}");
    /// `fa-solid fa-fax`.
    pub const FAX: Icon = Icon::new(Style::Solid, "fax", '\u{f1ac}', "\u{f1ac}");
    /// `fa-solid fa-feather`.
    pub const FEATHER: Icon = Icon::new(Style::Solid, "feather", '\u{f52d}', "\u{f52d}");
    /// `fa-solid fa-feather-alt`.
    pub const FEATHER_ALT: Icon = Icon::new(Style::Solid, "feather-alt", '\u{f56b}', "\u{f56b}");
    /// `fa-solid fa-feather-pointed`.
    pub const FEATHER_POINTED: Icon =
        Icon::new(Style::Solid, "feather-pointed", '\u{f56b}', "\u{f56b}");
    /// `fa-solid fa-feed`.
    pub const FEED: Icon = Icon::new(Style::Solid, "feed", '\u{f09e}', "\u{f09e}");
    /// `fa-solid fa-female`.
    pub const FEMALE: Icon = Icon::new(Style::Solid, "female", '\u{f182}', "\u{f182}");
    /// `fa-solid fa-ferry`.
    pub const FERRY: Icon = Icon::new(Style::Solid, "ferry", '\u{e4ea}', "\u{e4ea}");
    /// `fa-solid fa-fighter-jet`.
    pub const FIGHTER_JET: Icon = Icon::new(Style::Solid, "fighter-jet", '\u{f0fb}', "\u{f0fb}");
    /// `fa-solid fa-file`.
    pub const FILE: Icon = Icon::new(Style::Solid, "file", '\u{f15b}', "\u{f15b}");
    /// `fa-solid fa-file-alt`.
    pub const FILE_ALT: Icon = Icon::new(Style::Solid, "file-alt", '\u{f15c}', "\u{f15c}");
    /// `fa-solid fa-file-archive`.
    pub const FILE_ARCHIVE: Icon = Icon::new(Style::Solid, "file-archive", '\u{f1c6}', "\u{f1c6}");
    /// `fa-solid fa-file-arrow-down`.
    pub const FILE_ARROW_DOWN: Icon =
        Icon::new(Style::Solid, "file-arrow-down", '\u{f56d}', "\u{f56d}");
    /// `fa-solid fa-file-arrow-up`.
    pub const FILE_ARROW_UP: Icon =
        Icon::new(Style::Solid, "file-arrow-up", '\u{f574}', "\u{f574}");
    /// `fa-solid fa-file-audio`.
    pub const FILE_AUDIO: Icon = Icon::new(Style::Solid, "file-audio", '\u{f1c7}', "\u{f1c7}");
    /// `fa-solid fa-file-circle-check`.
    pub const FILE_CIRCLE_CHECK: Icon =
        Icon::new(Style::Solid, "file-circle-check", '\u{e5a0}', "\u{e5a0}");
    /// `fa-solid fa-file-circle-exclamation`.
    pub const FILE_CIRCLE_EXCLAMATION: Icon = Icon::new(
        Style::Solid,
        "file-circle-exclamation",
        '\u{e4eb}',
        "\u{e4eb}",
    );
    /// `fa-solid fa-file-circle-minus`.
    pub const FILE_CIRCLE_MINUS: Icon =
        Icon::new(Style::Solid, "file-circle-minus", '\u{e4ed}', "\u{e4ed}");
    /// `fa-solid fa-file-circle-plus`.
    pub const FILE_CIRCLE_PLUS: Icon =
        Icon::new(Style::Solid, "file-circle-plus", '\u{e494}', "\u{e494}");
    /// `fa-solid fa-file-circle-question`.
    pub const FILE_CIRCLE_QUESTION: Icon =
        Icon::new(Style::Solid, "file-circle-question", '\u{e4ef}', "\u{e4ef}");
    /// `fa-solid fa-file-circle-xmark`.
    pub const FILE_CIRCLE_XMARK: Icon =
        Icon::new(Style::Solid, "file-circle-xmark", '\u{e5a1}', "\u{e5a1}");
    /// `fa-solid fa-file-clipboard`.
    pub const FILE_CLIPBOARD: Icon =
        Icon::new(Style::Solid, "file-clipboard", '\u{f0ea}', "\u{f0ea}");
    /// `fa-solid fa-file-code`.
    pub const FILE_CODE: Icon = Icon::new(Style::Solid, "file-code", '\u{f1c9}', "\u{f1c9}");
    /// `fa-solid fa-file-contract`.
    pub const FILE_CONTRACT: Icon =
        Icon::new(Style::Solid, "file-contract", '\u{f56c}', "\u{f56c}");
    /// `fa-solid fa-file-csv`.
    pub const FILE_CSV: Icon = Icon::new(Style::Solid, "file-csv", '\u{f6dd}', "\u{f6dd}");
    /// `fa-solid fa-file-download`.
    pub const FILE_DOWNLOAD: Icon =
        Icon::new(Style::Solid, "file-download", '\u{f56d}', "\u{f56d}");
    /// `fa-solid fa-file-edit`.
    pub const FILE_EDIT: Icon = Icon::new(Style::Solid, "file-edit", '\u{f31c}', "\u{f31c}");
    /// `fa-solid fa-file-excel`.
    pub const FILE_EXCEL: Icon = Icon::new(Style::Solid, "file-excel", '\u{f1c3}', "\u{f1c3}");
    /// `fa-solid fa-file-export`.
    pub const FILE_EXPORT: Icon = Icon::new(Style::Solid, "file-export", '\u{f56e}', "\u{f56e}");
    /// `fa-solid fa-file-fragment`.
    pub const FILE_FRAGMENT: Icon =
        Icon::new(Style::Solid, "file-fragment", '\u{e697}', "\u{e697}");
    /// `fa-solid fa-file-half-dashed`.
    pub const FILE_HALF_DASHED: Icon =
        Icon::new(Style::Solid, "file-half-dashed", '\u{e698}', "\u{e698}");
    /// `fa-solid fa-file-image`.
    pub const FILE_IMAGE: Icon = Icon::new(Style::Solid, "file-image", '\u{f1c5}', "\u{f1c5}");
    /// `fa-solid fa-file-import`.
    pub const FILE_IMPORT: Icon = Icon::new(Style::Solid, "file-import", '\u{f56f}', "\u{f56f}");
    /// `fa-solid fa-file-invoice`.
    pub const FILE_INVOICE: Icon = Icon::new(Style::Solid, "file-invoice", '\u{f570}', "\u{f570}");
    /// `fa-solid fa-file-invoice-dollar`.
    pub const FILE_INVOICE_DOLLAR: Icon =
        Icon::new(Style::Solid, "file-invoice-dollar", '\u{f571}', "\u{f571}");
    /// `fa-solid fa-file-lines`.
    pub const FILE_LINES: Icon = Icon::new(Style::Solid, "file-lines", '\u{f15c}', "\u{f15c}");
    /// `fa-solid fa-file-medical`.
    pub const FILE_MEDICAL: Icon = Icon::new(Style::Solid, "file-medical", '\u{f477}', "\u{f477}");
    /// `fa-solid fa-file-medical-alt`.
    pub const FILE_MEDICAL_ALT: Icon =
        Icon::new(Style::Solid, "file-medical-alt", '\u{f478}', "\u{f478}");
    /// `fa-solid fa-file-pdf`.
    pub const FILE_PDF: Icon = Icon::new(Style::Solid, "file-pdf", '\u{f1c1}', "\u{f1c1}");
    /// `fa-solid fa-file-pen`.
    pub const FILE_PEN: Icon = Icon::new(Style::Solid, "file-pen", '\u{f31c}', "\u{f31c}");
    /// `fa-solid fa-file-powerpoint`.
    pub const FILE_POWERPOINT: Icon =
        Icon::new(Style::Solid, "file-powerpoint", '\u{f1c4}', "\u{f1c4}");
    /// `fa-solid fa-file-prescription`.
    pub const FILE_PRESCRIPTION: Icon =
        Icon::new(Style::Solid, "file-prescription", '\u{f572}', "\u{f572}");
    /// `fa-solid fa-file-shield`.
    pub const FILE_SHIELD: Icon = Icon::new(Style::Solid, "file-shield", '\u{e4f0}', "\u{e4f0}");
    /// `fa-solid fa-file-signature`.
    pub const FILE_SIGNATURE: Icon =
        Icon::new(Style::Solid, "file-signature", '\u{f573}', "\u{f573}");
    /// `fa-solid fa-file-text`.
    pub const FILE_TEXT: Icon = Icon::new(Style::Solid, "file-text", '\u{f15c}', "\u{f15c}");
    /// `fa-solid fa-file-upload`.
    pub const FILE_UPLOAD: Icon = Icon::new(Style::Solid, "file-upload", '\u{f574}', "\u{f574}");
    /// `fa-solid fa-file-video`.
    pub const FILE_VIDEO: Icon = Icon::new(Style::Solid, "file-video", '\u{f1c8}', "\u{f1c8}");
    /// `fa-solid fa-file-waveform`.
    pub const FILE_WAVEFORM: Icon =
        Icon::new(Style::Solid, "file-waveform", '\u{f478}', "\u{f478}");
    /// `fa-solid fa-file-word`.
    pub const FILE_WORD: Icon = Icon::new(Style::Solid, "file-word", '\u{f1c2}', "\u{f1c2}");
    /// `fa-solid fa-file-zipper`.
    pub const FILE_ZIPPER: Icon = Icon::new(Style::Solid, "file-zipper", '\u{f1c6}', "\u{f1c6}");
    /// `fa-solid fa-fill`.
    pub const FILL: Icon = Icon::new(Style::Solid, "fill", '\u{f575}', "\u{f575}");
    /// `fa-solid fa-fill-drip`.
    pub const FILL_DRIP: Icon = Icon::new(Style::Solid, "fill-drip", '\u{f576}', "\u{f576}");
    /// `fa-solid fa-film`.
    pub const FILM: Icon = Icon::new(Style::Solid, "film", '\u{f008}', "\u{f008}");
    /// `fa-solid fa-film-alt`.
    pub const FILM_ALT: Icon = Icon::new(Style::Solid, "film-alt", '\u{f008}', "\u{f008}");
    /// `fa-solid fa-film-simple`.
    pub const FILM_SIMPLE: Icon = Icon::new(Style::Solid, "film-simple", '\u{f008}', "\u{f008}");
    /// `fa-solid fa-filter`.
    pub const FILTER: Icon = Icon::new(Style::Solid, "filter", '\u{f0b0}', "\u{f0b0}");
    /// `fa-solid fa-filter-circle-dollar`.
    pub const FILTER_CIRCLE_DOLLAR: Icon =
        Icon::new(Style::Solid, "filter-circle-dollar", '\u{f662}', "\u{f662}");
    /// `fa-solid fa-filter-circle-xmark`.
    pub const FILTER_CIRCLE_XMARK: Icon =
        Icon::new(Style::Solid, "filter-circle-xmark", '\u{e17b}', "\u{e17b}");
    /// `fa-solid fa-fingerprint`.
    pub const FINGERPRINT: Icon = Icon::new(Style::Solid, "fingerprint", '\u{f577}', "\u{f577}");
    /// `fa-solid fa-fire`.
    pub const FIRE: Icon = Icon::new(Style::Solid, "fire", '\u{f06d}', "\u{f06d}");
    /// `fa-solid fa-fire-alt`.
    pub const FIRE_ALT: Icon = Icon::new(Style::Solid, "fire-alt", '\u{f7e4}', "\u{f7e4}");
    /// `fa-solid fa-fire-burner`.
    pub const FIRE_BURNER: Icon = Icon::new(Style::Solid, "fire-burner", '\u{e4f1}', "\u{e4f1}");
    /// `fa-solid fa-fire-extinguisher`.
    pub const FIRE_EXTINGUISHER: Icon =
        Icon::new(Style::Solid, "fire-extinguisher", '\u{f134}', "\u{f134}");
    /// `fa-solid fa-fire-flame-curved`.
    pub const FIRE_FLAME_CURVED: Icon =
        Icon::new(Style::Solid, "fire-flame-curved", '\u{f7e4}', "\u{f7e4}");
    /// `fa-solid fa-fire-flame-simple`.
    pub const FIRE_FLAME_SIMPLE: Icon =
        Icon::new(Style::Solid, "fire-flame-simple", '\u{f46a}', "\u{f46a}");
    /// `fa-solid fa-first-aid`.
    pub const FIRST_AID: Icon = Icon::new(Style::Solid, "first-aid", '\u{f479}', "\u{f479}");
    /// `fa-solid fa-fish`.
    pub const FISH: Icon = Icon::new(Style::Solid, "fish", '\u{f578}', "\u{f578}");
    /// `fa-solid fa-fish-fins`.
    pub const FISH_FINS: Icon = Icon::new(Style::Solid, "fish-fins", '\u{e4f2}', "\u{e4f2}");
    /// `fa-solid fa-fist-raised`.
    pub const FIST_RAISED: Icon = Icon::new(Style::Solid, "fist-raised", '\u{f6de}', "\u{f6de}");
    /// `fa-solid fa-flag`.
    pub const FLAG: Icon = Icon::new(Style::Solid, "flag", '\u{f024}', "\u{f024}");
    /// `fa-solid fa-flag-checkered`.
    pub const FLAG_CHECKERED: Icon =
        Icon::new(Style::Solid, "flag-checkered", '\u{f11e}', "\u{f11e}");
    /// `fa-solid fa-flag-usa`.
    pub const FLAG_USA: Icon = Icon::new(Style::Solid, "flag-usa", '\u{f74d}', "\u{f74d}");
    /// `fa-solid fa-flask`.
    pub const FLASK: Icon = Icon::new(Style::Solid, "flask", '\u{f0c3}', "\u{f0c3}");
    /// `fa-solid fa-flask-vial`.
    pub const FLASK_VIAL: Icon = Icon::new(Style::Solid, "flask-vial", '\u{e4f3}', "\u{e4f3}");
    /// `fa-solid fa-floppy-disk`.
    pub const FLOPPY_DISK: Icon = Icon::new(Style::Solid, "floppy-disk", '\u{f0c7}', "\u{f0c7}");
    /// `fa-solid fa-florin-sign`.
    pub const FLORIN_SIGN: Icon = Icon::new(Style::Solid, "florin-sign", '\u{e184}', "\u{e184}");
    /// `fa-solid fa-flushed`.
    pub const FLUSHED: Icon = Icon::new(Style::Solid, "flushed", '\u{f579}', "\u{f579}");
    /// `fa-solid fa-folder`.
    pub const FOLDER: Icon = Icon::new(Style::Solid, "folder", '\u{f07b}', "\u{f07b}");
    /// `fa-solid fa-folder-blank`.
    pub const FOLDER_BLANK: Icon = Icon::new(Style::Solid, "folder-blank", '\u{f07b}', "\u{f07b}");
    /// `fa-solid fa-folder-closed`.
    pub const FOLDER_CLOSED: Icon =
        Icon::new(Style::Solid, "folder-closed", '\u{e185}', "\u{e185}");
    /// `fa-solid fa-folder-minus`.
    pub const FOLDER_MINUS: Icon = Icon::new(Style::Solid, "folder-minus", '\u{f65d}', "\u{f65d}");
    /// `fa-solid fa-folder-open`.
    pub const FOLDER_OPEN: Icon = Icon::new(Style::Solid, "folder-open", '\u{f07c}', "\u{f07c}");
    /// `fa-solid fa-folder-plus`.
    pub const FOLDER_PLUS: Icon = Icon::new(Style::Solid, "folder-plus", '\u{f65e}', "\u{f65e}");
    /// `fa-solid fa-folder-tree`.
    pub const FOLDER_TREE: Icon = Icon::new(Style::Solid, "folder-tree", '\u{f802}', "\u{f802}");
    /// `fa-solid fa-font`.
    pub const FONT: Icon = Icon::new(Style::Solid, "font", '\u{f031}', "\u{f031}");
    /// `fa-solid fa-font-awesome`.
    pub const FONT_AWESOME: Icon = Icon::new(Style::Solid, "font-awesome", '\u{f2b4}', "\u{f2b4}");
    /// `fa-solid fa-font-awesome-flag`.
    pub const FONT_AWESOME_FLAG: Icon =
        Icon::new(Style::Solid, "font-awesome-flag", '\u{f2b4}', "\u{f2b4}");
    /// `fa-solid fa-font-awesome-logo-full`.
    pub const FONT_AWESOME_LOGO_FULL: Icon = Icon::new(
        Style::Solid,
        "font-awesome-logo-full",
        '\u{f2b4}',
        "\u{f2b4}",
    );
    /// `fa-solid fa-football`.
    pub const FOOTBALL: Icon = Icon::new(Style::Solid, "football", '\u{f44e}', "\u{f44e}");
    /// `fa-solid fa-football-ball`.
    pub const FOOTBALL_BALL: Icon =
        Icon::new(Style::Solid, "football-ball", '\u{f44e}', "\u{f44e}");
    /// `fa-solid fa-forward`.
    pub const FORWARD: Icon = Icon::new(Style::Solid, "forward", '\u{f04e}', "\u{f04e}");
    /// `fa-solid fa-forward-fast`.
    pub const FORWARD_FAST: Icon = Icon::new(Style::Solid, "forward-fast", '\u{f050}', "\u{f050}");
    /// `fa-solid fa-forward-step`.
    pub const FORWARD_STEP: Icon = Icon::new(Style::Solid, "forward-step", '\u{f051}', "\u{f051}");
    /// `fa-solid fa-franc-sign`.
    pub const FRANC_SIGN: Icon = Icon::new(Style::Solid, "franc-sign", '\u{e18f}', "\u{e18f}");
    /// `fa-solid fa-frog`.
    pub const FROG: Icon = Icon::new(Style::Solid, "frog", '\u{f52e}', "\u{f52e}");
    /// `fa-solid fa-frown`.
    pub const FROWN: Icon = Icon::new(Style::Solid, "frown", '\u{f119}', "\u{f119}");
    /// `fa-solid fa-frown-open`.
    pub const FROWN_OPEN: Icon = Icon::new(Style::Solid, "frown-open", '\u{f57a}', "\u{f57a}");
    /// `fa-solid fa-funnel-dollar`.
    pub const FUNNEL_DOLLAR: Icon =
        Icon::new(Style::Solid, "funnel-dollar", '\u{f662}', "\u{f662}");
    /// `fa-solid fa-futbol`.
    pub const FUTBOL: Icon = Icon::new(Style::Solid, "futbol", '\u{f1e3}', "\u{f1e3}");
    /// `fa-solid fa-futbol-ball`.
    pub const FUTBOL_BALL: Icon = Icon::new(Style::Solid, "futbol-ball", '\u{f1e3}', "\u{f1e3}");
    /// `fa-solid fa-g`.
    pub const G: Icon = Icon::new(Style::Solid, "g", '\u{47}', "\u{47}");
    /// `fa-solid fa-gamepad`.
    pub const GAMEPAD: Icon = Icon::new(Style::Solid, "gamepad", '\u{f11b}', "\u{f11b}");
    /// `fa-solid fa-gas-pump`.
    pub const GAS_PUMP: Icon = Icon::new(Style::Solid, "gas-pump", '\u{f52f}', "\u{f52f}");
    /// `fa-solid fa-gauge`.
    pub const GAUGE: Icon = Icon::new(Style::Solid, "gauge", '\u{f624}', "\u{f624}");
    /// `fa-solid fa-gauge-high`.
    pub const GAUGE_HIGH: Icon = Icon::new(Style::Solid, "gauge-high", '\u{f625}', "\u{f625}");
    /// `fa-solid fa-gauge-med`.
    pub const GAUGE_MED: Icon = Icon::new(Style::Solid, "gauge-med", '\u{f624}', "\u{f624}");
    /// `fa-solid fa-gauge-simple`.
    pub const GAUGE_SIMPLE: Icon = Icon::new(Style::Solid, "gauge-simple", '\u{f629}', "\u{f629}");
    /// `fa-solid fa-gauge-simple-high`.
    pub const GAUGE_SIMPLE_HIGH: Icon =
        Icon::new(Style::Solid, "gauge-simple-high", '\u{f62a}', "\u{f62a}");
    /// `fa-solid fa-gauge-simple-med`.
    pub const GAUGE_SIMPLE_MED: Icon =
        Icon::new(Style::Solid, "gauge-simple-med", '\u{f629}', "\u{f629}");
    /// `fa-solid fa-gavel`.
    pub const GAVEL: Icon = Icon::new(Style::Solid, "gavel", '\u{f0e3}', "\u{f0e3}");
    /// `fa-solid fa-gbp`.
    pub const GBP: Icon = Icon::new(Style::Solid, "gbp", '\u{f154}', "\u{f154}");
    /// `fa-solid fa-gear`.
    pub const GEAR: Icon = Icon::new(Style::Solid, "gear", '\u{f013}', "\u{f013}");
    /// `fa-solid fa-gears`.
    pub const GEARS: Icon = Icon::new(Style::Solid, "gears", '\u{f085}', "\u{f085}");
    /// `fa-solid fa-gem`.
    pub const GEM: Icon = Icon::new(Style::Solid, "gem", '\u{f3a5}', "\u{f3a5}");
    /// `fa-solid fa-gemini`.
    pub const GEMINI: Icon = Icon::new(Style::Solid, "gemini", '\u{e849}', "\u{e849}");
    /// `fa-solid fa-genderless`.
    pub const GENDERLESS: Icon = Icon::new(Style::Solid, "genderless", '\u{f22d}', "\u{f22d}");
    /// `fa-solid fa-ghost`.
    pub const GHOST: Icon = Icon::new(Style::Solid, "ghost", '\u{f6e2}', "\u{f6e2}");
    /// `fa-solid fa-gift`.
    pub const GIFT: Icon = Icon::new(Style::Solid, "gift", '\u{f06b}', "\u{f06b}");
    /// `fa-solid fa-gifts`.
    pub const GIFTS: Icon = Icon::new(Style::Solid, "gifts", '\u{f79c}', "\u{f79c}");
    /// `fa-solid fa-glass-cheers`.
    pub const GLASS_CHEERS: Icon = Icon::new(Style::Solid, "glass-cheers", '\u{f79f}', "\u{f79f}");
    /// `fa-solid fa-glass-martini`.
    pub const GLASS_MARTINI: Icon =
        Icon::new(Style::Solid, "glass-martini", '\u{f000}', "\u{f000}");
    /// `fa-solid fa-glass-martini-alt`.
    pub const GLASS_MARTINI_ALT: Icon =
        Icon::new(Style::Solid, "glass-martini-alt", '\u{f57b}', "\u{f57b}");
    /// `fa-solid fa-glass-water`.
    pub const GLASS_WATER: Icon = Icon::new(Style::Solid, "glass-water", '\u{e4f4}', "\u{e4f4}");
    /// `fa-solid fa-glass-water-droplet`.
    pub const GLASS_WATER_DROPLET: Icon =
        Icon::new(Style::Solid, "glass-water-droplet", '\u{e4f5}', "\u{e4f5}");
    /// `fa-solid fa-glass-whiskey`.
    pub const GLASS_WHISKEY: Icon =
        Icon::new(Style::Solid, "glass-whiskey", '\u{f7a0}', "\u{f7a0}");
    /// `fa-solid fa-glasses`.
    pub const GLASSES: Icon = Icon::new(Style::Solid, "glasses", '\u{f530}', "\u{f530}");
    /// `fa-solid fa-globe`.
    pub const GLOBE: Icon = Icon::new(Style::Solid, "globe", '\u{f0ac}', "\u{f0ac}");
    /// `fa-solid fa-globe-africa`.
    pub const GLOBE_AFRICA: Icon = Icon::new(Style::Solid, "globe-africa", '\u{f57c}', "\u{f57c}");
    /// `fa-solid fa-globe-americas`.
    pub const GLOBE_AMERICAS: Icon =
        Icon::new(Style::Solid, "globe-americas", '\u{f57d}', "\u{f57d}");
    /// `fa-solid fa-globe-asia`.
    pub const GLOBE_ASIA: Icon = Icon::new(Style::Solid, "globe-asia", '\u{f57e}', "\u{f57e}");
    /// `fa-solid fa-globe-europe`.
    pub const GLOBE_EUROPE: Icon = Icon::new(Style::Solid, "globe-europe", '\u{f7a2}', "\u{f7a2}");
    /// `fa-solid fa-globe-oceania`.
    pub const GLOBE_OCEANIA: Icon =
        Icon::new(Style::Solid, "globe-oceania", '\u{e47b}', "\u{e47b}");
    /// `fa-solid fa-golf-ball`.
    pub const GOLF_BALL: Icon = Icon::new(Style::Solid, "golf-ball", '\u{f450}', "\u{f450}");
    /// `fa-solid fa-golf-ball-tee`.
    pub const GOLF_BALL_TEE: Icon =
        Icon::new(Style::Solid, "golf-ball-tee", '\u{f450}', "\u{f450}");
    /// `fa-solid fa-gopuram`.
    pub const GOPURAM: Icon = Icon::new(Style::Solid, "gopuram", '\u{f664}', "\u{f664}");
    /// `fa-solid fa-graduation-cap`.
    pub const GRADUATION_CAP: Icon =
        Icon::new(Style::Solid, "graduation-cap", '\u{f19d}', "\u{f19d}");
    /// `fa-solid fa-greater-than`.
    pub const GREATER_THAN: Icon = Icon::new(Style::Solid, "greater-than", '\u{3e}', "\u{3e}");
    /// `fa-solid fa-greater-than-equal`.
    pub const GREATER_THAN_EQUAL: Icon =
        Icon::new(Style::Solid, "greater-than-equal", '\u{f532}', "\u{f532}");
    /// `fa-solid fa-grid-horizontal`.
    pub const GRID_HORIZONTAL: Icon =
        Icon::new(Style::Solid, "grid-horizontal", '\u{f58d}', "\u{f58d}");
    /// `fa-solid fa-grid-vertical`.
    pub const GRID_VERTICAL: Icon =
        Icon::new(Style::Solid, "grid-vertical", '\u{f58e}', "\u{f58e}");
    /// `fa-solid fa-grimace`.
    pub const GRIMACE: Icon = Icon::new(Style::Solid, "grimace", '\u{f57f}', "\u{f57f}");
    /// `fa-solid fa-grin`.
    pub const GRIN: Icon = Icon::new(Style::Solid, "grin", '\u{f580}', "\u{f580}");
    /// `fa-solid fa-grin-alt`.
    pub const GRIN_ALT: Icon = Icon::new(Style::Solid, "grin-alt", '\u{f581}', "\u{f581}");
    /// `fa-solid fa-grin-beam`.
    pub const GRIN_BEAM: Icon = Icon::new(Style::Solid, "grin-beam", '\u{f582}', "\u{f582}");
    /// `fa-solid fa-grin-beam-sweat`.
    pub const GRIN_BEAM_SWEAT: Icon =
        Icon::new(Style::Solid, "grin-beam-sweat", '\u{f583}', "\u{f583}");
    /// `fa-solid fa-grin-hearts`.
    pub const GRIN_HEARTS: Icon = Icon::new(Style::Solid, "grin-hearts", '\u{f584}', "\u{f584}");
    /// `fa-solid fa-grin-squint`.
    pub const GRIN_SQUINT: Icon = Icon::new(Style::Solid, "grin-squint", '\u{f585}', "\u{f585}");
    /// `fa-solid fa-grin-squint-tears`.
    pub const GRIN_SQUINT_TEARS: Icon =
        Icon::new(Style::Solid, "grin-squint-tears", '\u{f586}', "\u{f586}");
    /// `fa-solid fa-grin-stars`.
    pub const GRIN_STARS: Icon = Icon::new(Style::Solid, "grin-stars", '\u{f587}', "\u{f587}");
    /// `fa-solid fa-grin-tears`.
    pub const GRIN_TEARS: Icon = Icon::new(Style::Solid, "grin-tears", '\u{f588}', "\u{f588}");
    /// `fa-solid fa-grin-tongue`.
    pub const GRIN_TONGUE: Icon = Icon::new(Style::Solid, "grin-tongue", '\u{f589}', "\u{f589}");
    /// `fa-solid fa-grin-tongue-squint`.
    pub const GRIN_TONGUE_SQUINT: Icon =
        Icon::new(Style::Solid, "grin-tongue-squint", '\u{f58a}', "\u{f58a}");
    /// `fa-solid fa-grin-tongue-wink`.
    pub const GRIN_TONGUE_WINK: Icon =
        Icon::new(Style::Solid, "grin-tongue-wink", '\u{f58b}', "\u{f58b}");
    /// `fa-solid fa-grin-wink`.
    pub const GRIN_WINK: Icon = Icon::new(Style::Solid, "grin-wink", '\u{f58c}', "\u{f58c}");
    /// `fa-solid fa-grip`.
    pub const GRIP: Icon = Icon::new(Style::Solid, "grip", '\u{f58d}', "\u{f58d}");
    /// `fa-solid fa-grip-horizontal`.
    pub const GRIP_HORIZONTAL: Icon =
        Icon::new(Style::Solid, "grip-horizontal", '\u{f58d}', "\u{f58d}");
    /// `fa-solid fa-grip-lines`.
    pub const GRIP_LINES: Icon = Icon::new(Style::Solid, "grip-lines", '\u{f7a4}', "\u{f7a4}");
    /// `fa-solid fa-grip-lines-vertical`.
    pub const GRIP_LINES_VERTICAL: Icon =
        Icon::new(Style::Solid, "grip-lines-vertical", '\u{f7a5}', "\u{f7a5}");
    /// `fa-solid fa-grip-vertical`.
    pub const GRIP_VERTICAL: Icon =
        Icon::new(Style::Solid, "grip-vertical", '\u{f58e}', "\u{f58e}");
    /// `fa-solid fa-group-arrows-rotate`.
    pub const GROUP_ARROWS_ROTATE: Icon =
        Icon::new(Style::Solid, "group-arrows-rotate", '\u{e4f6}', "\u{e4f6}");
    /// `fa-solid fa-guarani-sign`.
    pub const GUARANI_SIGN: Icon = Icon::new(Style::Solid, "guarani-sign", '\u{e19a}', "\u{e19a}");
    /// `fa-solid fa-guitar`.
    pub const GUITAR: Icon = Icon::new(Style::Solid, "guitar", '\u{f7a6}', "\u{f7a6}");
    /// `fa-solid fa-gun`.
    pub const GUN: Icon = Icon::new(Style::Solid, "gun", '\u{e19b}', "\u{e19b}");
    /// `fa-solid fa-h`.
    pub const H: Icon = Icon::new(Style::Solid, "h", '\u{48}', "\u{48}");
    /// `fa-solid fa-h-square`.
    pub const H_SQUARE: Icon = Icon::new(Style::Solid, "h-square", '\u{f0fd}', "\u{f0fd}");
    /// `fa-solid fa-hamburger`.
    pub const HAMBURGER: Icon = Icon::new(Style::Solid, "hamburger", '\u{f805}', "\u{f805}");
    /// `fa-solid fa-hammer`.
    pub const HAMMER: Icon = Icon::new(Style::Solid, "hammer", '\u{f6e3}', "\u{f6e3}");
    /// `fa-solid fa-hamsa`.
    pub const HAMSA: Icon = Icon::new(Style::Solid, "hamsa", '\u{f665}', "\u{f665}");
    /// `fa-solid fa-hand`.
    pub const HAND: Icon = Icon::new(Style::Solid, "hand", '\u{f256}', "\u{f256}");
    /// `fa-solid fa-hand-back-fist`.
    pub const HAND_BACK_FIST: Icon =
        Icon::new(Style::Solid, "hand-back-fist", '\u{f255}', "\u{f255}");
    /// `fa-solid fa-hand-dots`.
    pub const HAND_DOTS: Icon = Icon::new(Style::Solid, "hand-dots", '\u{f461}', "\u{f461}");
    /// `fa-solid fa-hand-fist`.
    pub const HAND_FIST: Icon = Icon::new(Style::Solid, "hand-fist", '\u{f6de}', "\u{f6de}");
    /// `fa-solid fa-hand-holding`.
    pub const HAND_HOLDING: Icon = Icon::new(Style::Solid, "hand-holding", '\u{f4bd}', "\u{f4bd}");
    /// `fa-solid fa-hand-holding-dollar`.
    pub const HAND_HOLDING_DOLLAR: Icon =
        Icon::new(Style::Solid, "hand-holding-dollar", '\u{f4c0}', "\u{f4c0}");
    /// `fa-solid fa-hand-holding-droplet`.
    pub const HAND_HOLDING_DROPLET: Icon =
        Icon::new(Style::Solid, "hand-holding-droplet", '\u{f4c1}', "\u{f4c1}");
    /// `fa-solid fa-hand-holding-hand`.
    pub const HAND_HOLDING_HAND: Icon =
        Icon::new(Style::Solid, "hand-holding-hand", '\u{e4f7}', "\u{e4f7}");
    /// `fa-solid fa-hand-holding-heart`.
    pub const HAND_HOLDING_HEART: Icon =
        Icon::new(Style::Solid, "hand-holding-heart", '\u{f4be}', "\u{f4be}");
    /// `fa-solid fa-hand-holding-medical`.
    pub const HAND_HOLDING_MEDICAL: Icon =
        Icon::new(Style::Solid, "hand-holding-medical", '\u{e05c}', "\u{e05c}");
    /// `fa-solid fa-hand-holding-usd`.
    pub const HAND_HOLDING_USD: Icon =
        Icon::new(Style::Solid, "hand-holding-usd", '\u{f4c0}', "\u{f4c0}");
    /// `fa-solid fa-hand-holding-water`.
    pub const HAND_HOLDING_WATER: Icon =
        Icon::new(Style::Solid, "hand-holding-water", '\u{f4c1}', "\u{f4c1}");
    /// `fa-solid fa-hand-lizard`.
    pub const HAND_LIZARD: Icon = Icon::new(Style::Solid, "hand-lizard", '\u{f258}', "\u{f258}");
    /// `fa-solid fa-hand-middle-finger`.
    pub const HAND_MIDDLE_FINGER: Icon =
        Icon::new(Style::Solid, "hand-middle-finger", '\u{f806}', "\u{f806}");
    /// `fa-solid fa-hand-paper`.
    pub const HAND_PAPER: Icon = Icon::new(Style::Solid, "hand-paper", '\u{f256}', "\u{f256}");
    /// `fa-solid fa-hand-peace`.
    pub const HAND_PEACE: Icon = Icon::new(Style::Solid, "hand-peace", '\u{f25b}', "\u{f25b}");
    /// `fa-solid fa-hand-point-down`.
    pub const HAND_POINT_DOWN: Icon =
        Icon::new(Style::Solid, "hand-point-down", '\u{f0a7}', "\u{f0a7}");
    /// `fa-solid fa-hand-point-left`.
    pub const HAND_POINT_LEFT: Icon =
        Icon::new(Style::Solid, "hand-point-left", '\u{f0a5}', "\u{f0a5}");
    /// `fa-solid fa-hand-point-right`.
    pub const HAND_POINT_RIGHT: Icon =
        Icon::new(Style::Solid, "hand-point-right", '\u{f0a4}', "\u{f0a4}");
    /// `fa-solid fa-hand-point-up`.
    pub const HAND_POINT_UP: Icon =
        Icon::new(Style::Solid, "hand-point-up", '\u{f0a6}', "\u{f0a6}");
    /// `fa-solid fa-hand-pointer`.
    pub const HAND_POINTER: Icon = Icon::new(Style::Solid, "hand-pointer", '\u{f25a}', "\u{f25a}");
    /// `fa-solid fa-hand-rock`.
    pub const HAND_ROCK: Icon = Icon::new(Style::Solid, "hand-rock", '\u{f255}', "\u{f255}");
    /// `fa-solid fa-hand-scissors`.
    pub const HAND_SCISSORS: Icon =
        Icon::new(Style::Solid, "hand-scissors", '\u{f257}', "\u{f257}");
    /// `fa-solid fa-hand-sparkles`.
    pub const HAND_SPARKLES: Icon =
        Icon::new(Style::Solid, "hand-sparkles", '\u{e05d}', "\u{e05d}");
    /// `fa-solid fa-hand-spock`.
    pub const HAND_SPOCK: Icon = Icon::new(Style::Solid, "hand-spock", '\u{f259}', "\u{f259}");
    /// `fa-solid fa-handcuffs`.
    pub const HANDCUFFS: Icon = Icon::new(Style::Solid, "handcuffs", '\u{e4f8}', "\u{e4f8}");
    /// `fa-solid fa-hands`.
    pub const HANDS: Icon = Icon::new(Style::Solid, "hands", '\u{f2a7}', "\u{f2a7}");
    /// `fa-solid fa-hands-american-sign-language-interpreting`.
    pub const HANDS_AMERICAN_SIGN_LANGUAGE_INTERPRETING: Icon = Icon::new(
        Style::Solid,
        "hands-american-sign-language-interpreting",
        '\u{f2a3}',
        "\u{f2a3}",
    );
    /// `fa-solid fa-hands-asl-interpreting`.
    pub const HANDS_ASL_INTERPRETING: Icon = Icon::new(
        Style::Solid,
        "hands-asl-interpreting",
        '\u{f2a3}',
        "\u{f2a3}",
    );
    /// `fa-solid fa-hands-bound`.
    pub const HANDS_BOUND: Icon = Icon::new(Style::Solid, "hands-bound", '\u{e4f9}', "\u{e4f9}");
    /// `fa-solid fa-hands-bubbles`.
    pub const HANDS_BUBBLES: Icon =
        Icon::new(Style::Solid, "hands-bubbles", '\u{e05e}', "\u{e05e}");
    /// `fa-solid fa-hands-clapping`.
    pub const HANDS_CLAPPING: Icon =
        Icon::new(Style::Solid, "hands-clapping", '\u{e1a8}', "\u{e1a8}");
    /// `fa-solid fa-hands-helping`.
    pub const HANDS_HELPING: Icon =
        Icon::new(Style::Solid, "hands-helping", '\u{f4c4}', "\u{f4c4}");
    /// `fa-solid fa-hands-holding`.
    pub const HANDS_HOLDING: Icon =
        Icon::new(Style::Solid, "hands-holding", '\u{f4c2}', "\u{f4c2}");
    /// `fa-solid fa-hands-holding-child`.
    pub const HANDS_HOLDING_CHILD: Icon =
        Icon::new(Style::Solid, "hands-holding-child", '\u{e4fa}', "\u{e4fa}");
    /// `fa-solid fa-hands-holding-circle`.
    pub const HANDS_HOLDING_CIRCLE: Icon =
        Icon::new(Style::Solid, "hands-holding-circle", '\u{e4fb}', "\u{e4fb}");
    /// `fa-solid fa-hands-praying`.
    pub const HANDS_PRAYING: Icon =
        Icon::new(Style::Solid, "hands-praying", '\u{f684}', "\u{f684}");
    /// `fa-solid fa-hands-wash`.
    pub const HANDS_WASH: Icon = Icon::new(Style::Solid, "hands-wash", '\u{e05e}', "\u{e05e}");
    /// `fa-solid fa-handshake`.
    pub const HANDSHAKE: Icon = Icon::new(Style::Solid, "handshake", '\u{f2b5}', "\u{f2b5}");
    /// `fa-solid fa-handshake-alt`.
    pub const HANDSHAKE_ALT: Icon =
        Icon::new(Style::Solid, "handshake-alt", '\u{f2b5}', "\u{f2b5}");
    /// `fa-solid fa-handshake-alt-slash`.
    pub const HANDSHAKE_ALT_SLASH: Icon =
        Icon::new(Style::Solid, "handshake-alt-slash", '\u{e060}', "\u{e060}");
    /// `fa-solid fa-handshake-angle`.
    pub const HANDSHAKE_ANGLE: Icon =
        Icon::new(Style::Solid, "handshake-angle", '\u{f4c4}', "\u{f4c4}");
    /// `fa-solid fa-handshake-simple`.
    pub const HANDSHAKE_SIMPLE: Icon =
        Icon::new(Style::Solid, "handshake-simple", '\u{f2b5}', "\u{f2b5}");
    /// `fa-solid fa-handshake-simple-slash`.
    pub const HANDSHAKE_SIMPLE_SLASH: Icon = Icon::new(
        Style::Solid,
        "handshake-simple-slash",
        '\u{e060}',
        "\u{e060}",
    );
    /// `fa-solid fa-handshake-slash`.
    pub const HANDSHAKE_SLASH: Icon =
        Icon::new(Style::Solid, "handshake-slash", '\u{e060}', "\u{e060}");
    /// `fa-solid fa-hanukiah`.
    pub const HANUKIAH: Icon = Icon::new(Style::Solid, "hanukiah", '\u{f6e6}', "\u{f6e6}");
    /// `fa-solid fa-hard-drive`.
    pub const HARD_DRIVE: Icon = Icon::new(Style::Solid, "hard-drive", '\u{f0a0}', "\u{f0a0}");
    /// `fa-solid fa-hard-hat`.
    pub const HARD_HAT: Icon = Icon::new(Style::Solid, "hard-hat", '\u{f807}', "\u{f807}");
    /// `fa-solid fa-hard-of-hearing`.
    pub const HARD_OF_HEARING: Icon =
        Icon::new(Style::Solid, "hard-of-hearing", '\u{f2a4}', "\u{f2a4}");
    /// `fa-solid fa-hashtag`.
    pub const HASHTAG: Icon = Icon::new(Style::Solid, "hashtag", '\u{23}', "\u{23}");
    /// `fa-solid fa-hat-cowboy`.
    pub const HAT_COWBOY: Icon = Icon::new(Style::Solid, "hat-cowboy", '\u{f8c0}', "\u{f8c0}");
    /// `fa-solid fa-hat-cowboy-side`.
    pub const HAT_COWBOY_SIDE: Icon =
        Icon::new(Style::Solid, "hat-cowboy-side", '\u{f8c1}', "\u{f8c1}");
    /// `fa-solid fa-hat-hard`.
    pub const HAT_HARD: Icon = Icon::new(Style::Solid, "hat-hard", '\u{f807}', "\u{f807}");
    /// `fa-solid fa-hat-wizard`.
    pub const HAT_WIZARD: Icon = Icon::new(Style::Solid, "hat-wizard", '\u{f6e8}', "\u{f6e8}");
    /// `fa-solid fa-haykal`.
    pub const HAYKAL: Icon = Icon::new(Style::Solid, "haykal", '\u{f666}', "\u{f666}");
    /// `fa-solid fa-hdd`.
    pub const HDD: Icon = Icon::new(Style::Solid, "hdd", '\u{f0a0}', "\u{f0a0}");
    /// `fa-solid fa-head-side-cough`.
    pub const HEAD_SIDE_COUGH: Icon =
        Icon::new(Style::Solid, "head-side-cough", '\u{e061}', "\u{e061}");
    /// `fa-solid fa-head-side-cough-slash`.
    pub const HEAD_SIDE_COUGH_SLASH: Icon = Icon::new(
        Style::Solid,
        "head-side-cough-slash",
        '\u{e062}',
        "\u{e062}",
    );
    /// `fa-solid fa-head-side-mask`.
    pub const HEAD_SIDE_MASK: Icon =
        Icon::new(Style::Solid, "head-side-mask", '\u{e063}', "\u{e063}");
    /// `fa-solid fa-head-side-virus`.
    pub const HEAD_SIDE_VIRUS: Icon =
        Icon::new(Style::Solid, "head-side-virus", '\u{e064}', "\u{e064}");
    /// `fa-solid fa-header`.
    pub const HEADER: Icon = Icon::new(Style::Solid, "header", '\u{f1dc}', "\u{f1dc}");
    /// `fa-solid fa-heading`.
    pub const HEADING: Icon = Icon::new(Style::Solid, "heading", '\u{f1dc}', "\u{f1dc}");
    /// `fa-solid fa-headphones`.
    pub const HEADPHONES: Icon = Icon::new(Style::Solid, "headphones", '\u{f025}', "\u{f025}");
    /// `fa-solid fa-headphones-alt`.
    pub const HEADPHONES_ALT: Icon =
        Icon::new(Style::Solid, "headphones-alt", '\u{f025}', "\u{f025}");
    /// `fa-solid fa-headphones-simple`.
    pub const HEADPHONES_SIMPLE: Icon =
        Icon::new(Style::Solid, "headphones-simple", '\u{f025}', "\u{f025}");
    /// `fa-solid fa-headset`.
    pub const HEADSET: Icon = Icon::new(Style::Solid, "headset", '\u{f590}', "\u{f590}");
    /// `fa-solid fa-heart`.
    pub const HEART: Icon = Icon::new(Style::Solid, "heart", '\u{f004}', "\u{f004}");
    /// `fa-solid fa-heart-broken`.
    pub const HEART_BROKEN: Icon = Icon::new(Style::Solid, "heart-broken", '\u{f7a9}', "\u{f7a9}");
    /// `fa-solid fa-heart-circle-bolt`.
    pub const HEART_CIRCLE_BOLT: Icon =
        Icon::new(Style::Solid, "heart-circle-bolt", '\u{e4fc}', "\u{e4fc}");
    /// `fa-solid fa-heart-circle-check`.
    pub const HEART_CIRCLE_CHECK: Icon =
        Icon::new(Style::Solid, "heart-circle-check", '\u{e4fd}', "\u{e4fd}");
    /// `fa-solid fa-heart-circle-exclamation`.
    pub const HEART_CIRCLE_EXCLAMATION: Icon = Icon::new(
        Style::Solid,
        "heart-circle-exclamation",
        '\u{e4fe}',
        "\u{e4fe}",
    );
    /// `fa-solid fa-heart-circle-minus`.
    pub const HEART_CIRCLE_MINUS: Icon =
        Icon::new(Style::Solid, "heart-circle-minus", '\u{e4ff}', "\u{e4ff}");
    /// `fa-solid fa-heart-circle-plus`.
    pub const HEART_CIRCLE_PLUS: Icon =
        Icon::new(Style::Solid, "heart-circle-plus", '\u{e500}', "\u{e500}");
    /// `fa-solid fa-heart-circle-xmark`.
    pub const HEART_CIRCLE_XMARK: Icon =
        Icon::new(Style::Solid, "heart-circle-xmark", '\u{e501}', "\u{e501}");
    /// `fa-solid fa-heart-crack`.
    pub const HEART_CRACK: Icon = Icon::new(Style::Solid, "heart-crack", '\u{f7a9}', "\u{f7a9}");
    /// `fa-solid fa-heart-music-camera-bolt`.
    pub const HEART_MUSIC_CAMERA_BOLT: Icon = Icon::new(
        Style::Solid,
        "heart-music-camera-bolt",
        '\u{f86d}',
        "\u{f86d}",
    );
    /// `fa-solid fa-heart-pulse`.
    pub const HEART_PULSE: Icon = Icon::new(Style::Solid, "heart-pulse", '\u{f21e}', "\u{f21e}");
    /// `fa-solid fa-heartbeat`.
    pub const HEARTBEAT: Icon = Icon::new(Style::Solid, "heartbeat", '\u{f21e}', "\u{f21e}");
    /// `fa-solid fa-helicopter`.
    pub const HELICOPTER: Icon = Icon::new(Style::Solid, "helicopter", '\u{f533}', "\u{f533}");
    /// `fa-solid fa-helicopter-symbol`.
    pub const HELICOPTER_SYMBOL: Icon =
        Icon::new(Style::Solid, "helicopter-symbol", '\u{e502}', "\u{e502}");
    /// `fa-solid fa-helmet-safety`.
    pub const HELMET_SAFETY: Icon =
        Icon::new(Style::Solid, "helmet-safety", '\u{f807}', "\u{f807}");
    /// `fa-solid fa-helmet-un`.
    pub const HELMET_UN: Icon = Icon::new(Style::Solid, "helmet-un", '\u{e503}', "\u{e503}");
    /// `fa-solid fa-heptagon`.
    pub const HEPTAGON: Icon = Icon::new(Style::Solid, "heptagon", '\u{e820}', "\u{e820}");
    /// `fa-solid fa-hexagon`.
    pub const HEXAGON: Icon = Icon::new(Style::Solid, "hexagon", '\u{f312}', "\u{f312}");
    /// `fa-solid fa-hexagon-nodes`.
    pub const HEXAGON_NODES: Icon =
        Icon::new(Style::Solid, "hexagon-nodes", '\u{e699}', "\u{e699}");
    /// `fa-solid fa-hexagon-nodes-bolt`.
    pub const HEXAGON_NODES_BOLT: Icon =
        Icon::new(Style::Solid, "hexagon-nodes-bolt", '\u{e69a}', "\u{e69a}");
    /// `fa-solid fa-highlighter`.
    pub const HIGHLIGHTER: Icon = Icon::new(Style::Solid, "highlighter", '\u{f591}', "\u{f591}");
    /// `fa-solid fa-hiking`.
    pub const HIKING: Icon = Icon::new(Style::Solid, "hiking", '\u{f6ec}', "\u{f6ec}");
    /// `fa-solid fa-hill-avalanche`.
    pub const HILL_AVALANCHE: Icon =
        Icon::new(Style::Solid, "hill-avalanche", '\u{e507}', "\u{e507}");
    /// `fa-solid fa-hill-rockslide`.
    pub const HILL_ROCKSLIDE: Icon =
        Icon::new(Style::Solid, "hill-rockslide", '\u{e508}', "\u{e508}");
    /// `fa-solid fa-hippo`.
    pub const HIPPO: Icon = Icon::new(Style::Solid, "hippo", '\u{f6ed}', "\u{f6ed}");
    /// `fa-solid fa-history`.
    pub const HISTORY: Icon = Icon::new(Style::Solid, "history", '\u{f1da}', "\u{f1da}");
    /// `fa-solid fa-hockey-puck`.
    pub const HOCKEY_PUCK: Icon = Icon::new(Style::Solid, "hockey-puck", '\u{f453}', "\u{f453}");
    /// `fa-solid fa-holly-berry`.
    pub const HOLLY_BERRY: Icon = Icon::new(Style::Solid, "holly-berry", '\u{f7aa}', "\u{f7aa}");
    /// `fa-solid fa-home`.
    pub const HOME: Icon = Icon::new(Style::Solid, "home", '\u{f015}', "\u{f015}");
    /// `fa-solid fa-home-alt`.
    pub const HOME_ALT: Icon = Icon::new(Style::Solid, "home-alt", '\u{f015}', "\u{f015}");
    /// `fa-solid fa-home-lg`.
    pub const HOME_LG: Icon = Icon::new(Style::Solid, "home-lg", '\u{e3af}', "\u{e3af}");
    /// `fa-solid fa-home-lg-alt`.
    pub const HOME_LG_ALT: Icon = Icon::new(Style::Solid, "home-lg-alt", '\u{f015}', "\u{f015}");
    /// `fa-solid fa-home-user`.
    pub const HOME_USER: Icon = Icon::new(Style::Solid, "home-user", '\u{e1b0}', "\u{e1b0}");
    /// `fa-solid fa-horse`.
    pub const HORSE: Icon = Icon::new(Style::Solid, "horse", '\u{f6f0}', "\u{f6f0}");
    /// `fa-solid fa-horse-head`.
    pub const HORSE_HEAD: Icon = Icon::new(Style::Solid, "horse-head", '\u{f7ab}', "\u{f7ab}");
    /// `fa-solid fa-hospital`.
    pub const HOSPITAL: Icon = Icon::new(Style::Solid, "hospital", '\u{f0f8}', "\u{f0f8}");
    /// `fa-solid fa-hospital-alt`.
    pub const HOSPITAL_ALT: Icon = Icon::new(Style::Solid, "hospital-alt", '\u{f0f8}', "\u{f0f8}");
    /// `fa-solid fa-hospital-symbol`.
    pub const HOSPITAL_SYMBOL: Icon =
        Icon::new(Style::Solid, "hospital-symbol", '\u{f47e}', "\u{f47e}");
    /// `fa-solid fa-hospital-user`.
    pub const HOSPITAL_USER: Icon =
        Icon::new(Style::Solid, "hospital-user", '\u{f80d}', "\u{f80d}");
    /// `fa-solid fa-hospital-wide`.
    pub const HOSPITAL_WIDE: Icon =
        Icon::new(Style::Solid, "hospital-wide", '\u{f0f8}', "\u{f0f8}");
    /// `fa-solid fa-hot-tub`.
    pub const HOT_TUB: Icon = Icon::new(Style::Solid, "hot-tub", '\u{f593}', "\u{f593}");
    /// `fa-solid fa-hot-tub-person`.
    pub const HOT_TUB_PERSON: Icon =
        Icon::new(Style::Solid, "hot-tub-person", '\u{f593}', "\u{f593}");
    /// `fa-solid fa-hotdog`.
    pub const HOTDOG: Icon = Icon::new(Style::Solid, "hotdog", '\u{f80f}', "\u{f80f}");
    /// `fa-solid fa-hotel`.
    pub const HOTEL: Icon = Icon::new(Style::Solid, "hotel", '\u{f594}', "\u{f594}");
    /// `fa-solid fa-hourglass`.
    pub const HOURGLASS: Icon = Icon::new(Style::Solid, "hourglass", '\u{f254}', "\u{f254}");
    /// `fa-solid fa-hourglass-1`.
    pub const HOURGLASS_1: Icon = Icon::new(Style::Solid, "hourglass-1", '\u{f251}', "\u{f251}");
    /// `fa-solid fa-hourglass-2`.
    pub const HOURGLASS_2: Icon = Icon::new(Style::Solid, "hourglass-2", '\u{f252}', "\u{f252}");
    /// `fa-solid fa-hourglass-3`.
    pub const HOURGLASS_3: Icon = Icon::new(Style::Solid, "hourglass-3", '\u{f253}', "\u{f253}");
    /// `fa-solid fa-hourglass-empty`.
    pub const HOURGLASS_EMPTY: Icon =
        Icon::new(Style::Solid, "hourglass-empty", '\u{f254}', "\u{f254}");
    /// `fa-solid fa-hourglass-end`.
    pub const HOURGLASS_END: Icon =
        Icon::new(Style::Solid, "hourglass-end", '\u{f253}', "\u{f253}");
    /// `fa-solid fa-hourglass-half`.
    pub const HOURGLASS_HALF: Icon =
        Icon::new(Style::Solid, "hourglass-half", '\u{f252}', "\u{f252}");
    /// `fa-solid fa-hourglass-start`.
    pub const HOURGLASS_START: Icon =
        Icon::new(Style::Solid, "hourglass-start", '\u{f251}', "\u{f251}");
    /// `fa-solid fa-house`.
    pub const HOUSE: Icon = Icon::new(Style::Solid, "house", '\u{f015}', "\u{f015}");
    /// `fa-solid fa-house-chimney`.
    pub const HOUSE_CHIMNEY: Icon =
        Icon::new(Style::Solid, "house-chimney", '\u{e3af}', "\u{e3af}");
    /// `fa-solid fa-house-chimney-crack`.
    pub const HOUSE_CHIMNEY_CRACK: Icon =
        Icon::new(Style::Solid, "house-chimney-crack", '\u{f6f1}', "\u{f6f1}");
    /// `fa-solid fa-house-chimney-medical`.
    pub const HOUSE_CHIMNEY_MEDICAL: Icon = Icon::new(
        Style::Solid,
        "house-chimney-medical",
        '\u{f7f2}',
        "\u{f7f2}",
    );
    /// `fa-solid fa-house-chimney-user`.
    pub const HOUSE_CHIMNEY_USER: Icon =
        Icon::new(Style::Solid, "house-chimney-user", '\u{e065}', "\u{e065}");
    /// `fa-solid fa-house-chimney-window`.
    pub const HOUSE_CHIMNEY_WINDOW: Icon =
        Icon::new(Style::Solid, "house-chimney-window", '\u{e00d}', "\u{e00d}");
    /// `fa-solid fa-house-circle-check`.
    pub const HOUSE_CIRCLE_CHECK: Icon =
        Icon::new(Style::Solid, "house-circle-check", '\u{e509}', "\u{e509}");
    /// `fa-solid fa-house-circle-exclamation`.
    pub const HOUSE_CIRCLE_EXCLAMATION: Icon = Icon::new(
        Style::Solid,
        "house-circle-exclamation",
        '\u{e50a}',
        "\u{e50a}",
    );
    /// `fa-solid fa-house-circle-xmark`.
    pub const HOUSE_CIRCLE_XMARK: Icon =
        Icon::new(Style::Solid, "house-circle-xmark", '\u{e50b}', "\u{e50b}");
    /// `fa-solid fa-house-crack`.
    pub const HOUSE_CRACK: Icon = Icon::new(Style::Solid, "house-crack", '\u{e3b1}', "\u{e3b1}");
    /// `fa-solid fa-house-damage`.
    pub const HOUSE_DAMAGE: Icon = Icon::new(Style::Solid, "house-damage", '\u{f6f1}', "\u{f6f1}");
    /// `fa-solid fa-house-fire`.
    pub const HOUSE_FIRE: Icon = Icon::new(Style::Solid, "house-fire", '\u{e50c}', "\u{e50c}");
    /// `fa-solid fa-house-flag`.
    pub const HOUSE_FLAG: Icon = Icon::new(Style::Solid, "house-flag", '\u{e50d}', "\u{e50d}");
    /// `fa-solid fa-house-flood-water`.
    pub const HOUSE_FLOOD_WATER: Icon =
        Icon::new(Style::Solid, "house-flood-water", '\u{e50e}', "\u{e50e}");
    /// `fa-solid fa-house-flood-water-circle-arrow-right`.
    pub const HOUSE_FLOOD_WATER_CIRCLE_ARROW_RIGHT: Icon = Icon::new(
        Style::Solid,
        "house-flood-water-circle-arrow-right",
        '\u{e50f}',
        "\u{e50f}",
    );
    /// `fa-solid fa-house-laptop`.
    pub const HOUSE_LAPTOP: Icon = Icon::new(Style::Solid, "house-laptop", '\u{e066}', "\u{e066}");
    /// `fa-solid fa-house-lock`.
    pub const HOUSE_LOCK: Icon = Icon::new(Style::Solid, "house-lock", '\u{e510}', "\u{e510}");
    /// `fa-solid fa-house-medical`.
    pub const HOUSE_MEDICAL: Icon =
        Icon::new(Style::Solid, "house-medical", '\u{e3b2}', "\u{e3b2}");
    /// `fa-solid fa-house-medical-circle-check`.
    pub const HOUSE_MEDICAL_CIRCLE_CHECK: Icon = Icon::new(
        Style::Solid,
        "house-medical-circle-check",
        '\u{e511}',
        "\u{e511}",
    );
    /// `fa-solid fa-house-medical-circle-exclamation`.
    pub const HOUSE_MEDICAL_CIRCLE_EXCLAMATION: Icon = Icon::new(
        Style::Solid,
        "house-medical-circle-exclamation",
        '\u{e512}',
        "\u{e512}",
    );
    /// `fa-solid fa-house-medical-circle-xmark`.
    pub const HOUSE_MEDICAL_CIRCLE_XMARK: Icon = Icon::new(
        Style::Solid,
        "house-medical-circle-xmark",
        '\u{e513}',
        "\u{e513}",
    );
    /// `fa-solid fa-house-medical-flag`.
    pub const HOUSE_MEDICAL_FLAG: Icon =
        Icon::new(Style::Solid, "house-medical-flag", '\u{e514}', "\u{e514}");
    /// `fa-solid fa-house-signal`.
    pub const HOUSE_SIGNAL: Icon = Icon::new(Style::Solid, "house-signal", '\u{e012}', "\u{e012}");
    /// `fa-solid fa-house-tsunami`.
    pub const HOUSE_TSUNAMI: Icon =
        Icon::new(Style::Solid, "house-tsunami", '\u{e515}', "\u{e515}");
    /// `fa-solid fa-house-user`.
    pub const HOUSE_USER: Icon = Icon::new(Style::Solid, "house-user", '\u{e1b0}', "\u{e1b0}");
    /// `fa-solid fa-hryvnia`.
    pub const HRYVNIA: Icon = Icon::new(Style::Solid, "hryvnia", '\u{f6f2}', "\u{f6f2}");
    /// `fa-solid fa-hryvnia-sign`.
    pub const HRYVNIA_SIGN: Icon = Icon::new(Style::Solid, "hryvnia-sign", '\u{f6f2}', "\u{f6f2}");
    /// `fa-solid fa-hurricane`.
    pub const HURRICANE: Icon = Icon::new(Style::Solid, "hurricane", '\u{f751}', "\u{f751}");
    /// `fa-solid fa-i`.
    pub const I: Icon = Icon::new(Style::Solid, "i", '\u{49}', "\u{49}");
    /// `fa-solid fa-i-cursor`.
    pub const I_CURSOR: Icon = Icon::new(Style::Solid, "i-cursor", '\u{f246}', "\u{f246}");
    /// `fa-solid fa-ice-cream`.
    pub const ICE_CREAM: Icon = Icon::new(Style::Solid, "ice-cream", '\u{f810}', "\u{f810}");
    /// `fa-solid fa-icicles`.
    pub const ICICLES: Icon = Icon::new(Style::Solid, "icicles", '\u{f7ad}', "\u{f7ad}");
    /// `fa-solid fa-icons`.
    pub const ICONS: Icon = Icon::new(Style::Solid, "icons", '\u{f86d}', "\u{f86d}");
    /// `fa-solid fa-id-badge`.
    pub const ID_BADGE: Icon = Icon::new(Style::Solid, "id-badge", '\u{f2c1}', "\u{f2c1}");
    /// `fa-solid fa-id-card`.
    pub const ID_CARD: Icon = Icon::new(Style::Solid, "id-card", '\u{f2c2}', "\u{f2c2}");
    /// `fa-solid fa-id-card-alt`.
    pub const ID_CARD_ALT: Icon = Icon::new(Style::Solid, "id-card-alt", '\u{f47f}', "\u{f47f}");
    /// `fa-solid fa-id-card-clip`.
    pub const ID_CARD_CLIP: Icon = Icon::new(Style::Solid, "id-card-clip", '\u{f47f}', "\u{f47f}");
    /// `fa-solid fa-igloo`.
    pub const IGLOO: Icon = Icon::new(Style::Solid, "igloo", '\u{f7ae}', "\u{f7ae}");
    /// `fa-solid fa-ils`.
    pub const ILS: Icon = Icon::new(Style::Solid, "ils", '\u{f20b}', "\u{f20b}");
    /// `fa-solid fa-image`.
    pub const IMAGE: Icon = Icon::new(Style::Solid, "image", '\u{f03e}', "\u{f03e}");
    /// `fa-solid fa-image-portrait`.
    pub const IMAGE_PORTRAIT: Icon =
        Icon::new(Style::Solid, "image-portrait", '\u{f3e0}', "\u{f3e0}");
    /// `fa-solid fa-images`.
    pub const IMAGES: Icon = Icon::new(Style::Solid, "images", '\u{f302}', "\u{f302}");
    /// `fa-solid fa-inbox`.
    pub const INBOX: Icon = Icon::new(Style::Solid, "inbox", '\u{f01c}', "\u{f01c}");
    /// `fa-solid fa-indent`.
    pub const INDENT: Icon = Icon::new(Style::Solid, "indent", '\u{f03c}', "\u{f03c}");
    /// `fa-solid fa-indian-rupee`.
    pub const INDIAN_RUPEE: Icon = Icon::new(Style::Solid, "indian-rupee", '\u{e1bc}', "\u{e1bc}");
    /// `fa-solid fa-indian-rupee-sign`.
    pub const INDIAN_RUPEE_SIGN: Icon =
        Icon::new(Style::Solid, "indian-rupee-sign", '\u{e1bc}', "\u{e1bc}");
    /// `fa-solid fa-industry`.
    pub const INDUSTRY: Icon = Icon::new(Style::Solid, "industry", '\u{f275}', "\u{f275}");
    /// `fa-solid fa-infinity`.
    pub const INFINITY: Icon = Icon::new(Style::Solid, "infinity", '\u{f534}', "\u{f534}");
    /// `fa-solid fa-info`.
    pub const INFO: Icon = Icon::new(Style::Solid, "info", '\u{f129}', "\u{f129}");
    /// `fa-solid fa-info-circle`.
    pub const INFO_CIRCLE: Icon = Icon::new(Style::Solid, "info-circle", '\u{f05a}', "\u{f05a}");
    /// `fa-solid fa-inr`.
    pub const INR: Icon = Icon::new(Style::Solid, "inr", '\u{e1bc}', "\u{e1bc}");
    /// `fa-solid fa-institution`.
    pub const INSTITUTION: Icon = Icon::new(Style::Solid, "institution", '\u{f19c}', "\u{f19c}");
    /// `fa-solid fa-italic`.
    pub const ITALIC: Icon = Icon::new(Style::Solid, "italic", '\u{f033}', "\u{f033}");
    /// `fa-solid fa-j`.
    pub const J: Icon = Icon::new(Style::Solid, "j", '\u{4a}', "\u{4a}");
    /// `fa-solid fa-jar`.
    pub const JAR: Icon = Icon::new(Style::Solid, "jar", '\u{e516}', "\u{e516}");
    /// `fa-solid fa-jar-wheat`.
    pub const JAR_WHEAT: Icon = Icon::new(Style::Solid, "jar-wheat", '\u{e517}', "\u{e517}");
    /// `fa-solid fa-jedi`.
    pub const JEDI: Icon = Icon::new(Style::Solid, "jedi", '\u{f669}', "\u{f669}");
    /// `fa-solid fa-jet-fighter`.
    pub const JET_FIGHTER: Icon = Icon::new(Style::Solid, "jet-fighter", '\u{f0fb}', "\u{f0fb}");
    /// `fa-solid fa-jet-fighter-up`.
    pub const JET_FIGHTER_UP: Icon =
        Icon::new(Style::Solid, "jet-fighter-up", '\u{e518}', "\u{e518}");
    /// `fa-solid fa-joint`.
    pub const JOINT: Icon = Icon::new(Style::Solid, "joint", '\u{f595}', "\u{f595}");
    /// `fa-solid fa-journal-whills`.
    pub const JOURNAL_WHILLS: Icon =
        Icon::new(Style::Solid, "journal-whills", '\u{f66a}', "\u{f66a}");
    /// `fa-solid fa-jpy`.
    pub const JPY: Icon = Icon::new(Style::Solid, "jpy", '\u{f157}', "\u{f157}");
    /// `fa-solid fa-jug-detergent`.
    pub const JUG_DETERGENT: Icon =
        Icon::new(Style::Solid, "jug-detergent", '\u{e519}', "\u{e519}");
    /// `fa-solid fa-k`.
    pub const K: Icon = Icon::new(Style::Solid, "k", '\u{4b}', "\u{4b}");
    /// `fa-solid fa-kaaba`.
    pub const KAABA: Icon = Icon::new(Style::Solid, "kaaba", '\u{f66b}', "\u{f66b}");
    /// `fa-solid fa-key`.
    pub const KEY: Icon = Icon::new(Style::Solid, "key", '\u{f084}', "\u{f084}");
    /// `fa-solid fa-keyboard`.
    pub const KEYBOARD: Icon = Icon::new(Style::Solid, "keyboard", '\u{f11c}', "\u{f11c}");
    /// `fa-solid fa-khanda`.
    pub const KHANDA: Icon = Icon::new(Style::Solid, "khanda", '\u{f66d}', "\u{f66d}");
    /// `fa-solid fa-kip-sign`.
    pub const KIP_SIGN: Icon = Icon::new(Style::Solid, "kip-sign", '\u{e1c4}', "\u{e1c4}");
    /// `fa-solid fa-kiss`.
    pub const KISS: Icon = Icon::new(Style::Solid, "kiss", '\u{f596}', "\u{f596}");
    /// `fa-solid fa-kiss-beam`.
    pub const KISS_BEAM: Icon = Icon::new(Style::Solid, "kiss-beam", '\u{f597}', "\u{f597}");
    /// `fa-solid fa-kiss-wink-heart`.
    pub const KISS_WINK_HEART: Icon =
        Icon::new(Style::Solid, "kiss-wink-heart", '\u{f598}', "\u{f598}");
    /// `fa-solid fa-kit-medical`.
    pub const KIT_MEDICAL: Icon = Icon::new(Style::Solid, "kit-medical", '\u{f479}', "\u{f479}");
    /// `fa-solid fa-kitchen-set`.
    pub const KITCHEN_SET: Icon = Icon::new(Style::Solid, "kitchen-set", '\u{e51a}', "\u{e51a}");
    /// `fa-solid fa-kiwi-bird`.
    pub const KIWI_BIRD: Icon = Icon::new(Style::Solid, "kiwi-bird", '\u{f535}', "\u{f535}");
    /// `fa-solid fa-krw`.
    pub const KRW: Icon = Icon::new(Style::Solid, "krw", '\u{f159}', "\u{f159}");
    /// `fa-solid fa-l`.
    pub const L: Icon = Icon::new(Style::Solid, "l", '\u{4c}', "\u{4c}");
    /// `fa-solid fa-ladder-water`.
    pub const LADDER_WATER: Icon = Icon::new(Style::Solid, "ladder-water", '\u{f5c5}', "\u{f5c5}");
    /// `fa-solid fa-land-mine-on`.
    pub const LAND_MINE_ON: Icon = Icon::new(Style::Solid, "land-mine-on", '\u{e51b}', "\u{e51b}");
    /// `fa-solid fa-landmark`.
    pub const LANDMARK: Icon = Icon::new(Style::Solid, "landmark", '\u{f66f}', "\u{f66f}");
    /// `fa-solid fa-landmark-alt`.
    pub const LANDMARK_ALT: Icon = Icon::new(Style::Solid, "landmark-alt", '\u{f752}', "\u{f752}");
    /// `fa-solid fa-landmark-dome`.
    pub const LANDMARK_DOME: Icon =
        Icon::new(Style::Solid, "landmark-dome", '\u{f752}', "\u{f752}");
    /// `fa-solid fa-landmark-flag`.
    pub const LANDMARK_FLAG: Icon =
        Icon::new(Style::Solid, "landmark-flag", '\u{e51c}', "\u{e51c}");
    /// `fa-solid fa-language`.
    pub const LANGUAGE: Icon = Icon::new(Style::Solid, "language", '\u{f1ab}', "\u{f1ab}");
    /// `fa-solid fa-laptop`.
    pub const LAPTOP: Icon = Icon::new(Style::Solid, "laptop", '\u{f109}', "\u{f109}");
    /// `fa-solid fa-laptop-code`.
    pub const LAPTOP_CODE: Icon = Icon::new(Style::Solid, "laptop-code", '\u{f5fc}', "\u{f5fc}");
    /// `fa-solid fa-laptop-file`.
    pub const LAPTOP_FILE: Icon = Icon::new(Style::Solid, "laptop-file", '\u{e51d}', "\u{e51d}");
    /// `fa-solid fa-laptop-house`.
    pub const LAPTOP_HOUSE: Icon = Icon::new(Style::Solid, "laptop-house", '\u{e066}', "\u{e066}");
    /// `fa-solid fa-laptop-medical`.
    pub const LAPTOP_MEDICAL: Icon =
        Icon::new(Style::Solid, "laptop-medical", '\u{f812}', "\u{f812}");
    /// `fa-solid fa-lari-sign`.
    pub const LARI_SIGN: Icon = Icon::new(Style::Solid, "lari-sign", '\u{e1c8}', "\u{e1c8}");
    /// `fa-solid fa-laugh`.
    pub const LAUGH: Icon = Icon::new(Style::Solid, "laugh", '\u{f599}', "\u{f599}");
    /// `fa-solid fa-laugh-beam`.
    pub const LAUGH_BEAM: Icon = Icon::new(Style::Solid, "laugh-beam", '\u{f59a}', "\u{f59a}");
    /// `fa-solid fa-laugh-squint`.
    pub const LAUGH_SQUINT: Icon = Icon::new(Style::Solid, "laugh-squint", '\u{f59b}', "\u{f59b}");
    /// `fa-solid fa-laugh-wink`.
    pub const LAUGH_WINK: Icon = Icon::new(Style::Solid, "laugh-wink", '\u{f59c}', "\u{f59c}");
    /// `fa-solid fa-layer-group`.
    pub const LAYER_GROUP: Icon = Icon::new(Style::Solid, "layer-group", '\u{f5fd}', "\u{f5fd}");
    /// `fa-solid fa-leaf`.
    pub const LEAF: Icon = Icon::new(Style::Solid, "leaf", '\u{f06c}', "\u{f06c}");
    /// `fa-solid fa-left-long`.
    pub const LEFT_LONG: Icon = Icon::new(Style::Solid, "left-long", '\u{f30a}', "\u{f30a}");
    /// `fa-solid fa-left-right`.
    pub const LEFT_RIGHT: Icon = Icon::new(Style::Solid, "left-right", '\u{f337}', "\u{f337}");
    /// `fa-solid fa-legal`.
    pub const LEGAL: Icon = Icon::new(Style::Solid, "legal", '\u{f0e3}', "\u{f0e3}");
    /// `fa-solid fa-lemon`.
    pub const LEMON: Icon = Icon::new(Style::Solid, "lemon", '\u{f094}', "\u{f094}");
    /// `fa-solid fa-leo`.
    pub const LEO: Icon = Icon::new(Style::Solid, "leo", '\u{e84a}', "\u{e84a}");
    /// `fa-solid fa-less-than`.
    pub const LESS_THAN: Icon = Icon::new(Style::Solid, "less-than", '\u{3c}', "\u{3c}");
    /// `fa-solid fa-less-than-equal`.
    pub const LESS_THAN_EQUAL: Icon =
        Icon::new(Style::Solid, "less-than-equal", '\u{f537}', "\u{f537}");
    /// `fa-solid fa-level-down`.
    pub const LEVEL_DOWN: Icon = Icon::new(Style::Solid, "level-down", '\u{f149}', "\u{f149}");
    /// `fa-solid fa-level-down-alt`.
    pub const LEVEL_DOWN_ALT: Icon =
        Icon::new(Style::Solid, "level-down-alt", '\u{f3be}', "\u{f3be}");
    /// `fa-solid fa-level-up`.
    pub const LEVEL_UP: Icon = Icon::new(Style::Solid, "level-up", '\u{f148}', "\u{f148}");
    /// `fa-solid fa-level-up-alt`.
    pub const LEVEL_UP_ALT: Icon = Icon::new(Style::Solid, "level-up-alt", '\u{f3bf}', "\u{f3bf}");
    /// `fa-solid fa-libra`.
    pub const LIBRA: Icon = Icon::new(Style::Solid, "libra", '\u{e84b}', "\u{e84b}");
    /// `fa-solid fa-life-ring`.
    pub const LIFE_RING: Icon = Icon::new(Style::Solid, "life-ring", '\u{f1cd}', "\u{f1cd}");
    /// `fa-solid fa-lightbulb`.
    pub const LIGHTBULB: Icon = Icon::new(Style::Solid, "lightbulb", '\u{f0eb}', "\u{f0eb}");
    /// `fa-solid fa-line-chart`.
    pub const LINE_CHART: Icon = Icon::new(Style::Solid, "line-chart", '\u{f201}', "\u{f201}");
    /// `fa-solid fa-lines-leaning`.
    pub const LINES_LEANING: Icon =
        Icon::new(Style::Solid, "lines-leaning", '\u{e51e}', "\u{e51e}");
    /// `fa-solid fa-link`.
    pub const LINK: Icon = Icon::new(Style::Solid, "link", '\u{f0c1}', "\u{f0c1}");
    /// `fa-solid fa-link-slash`.
    pub const LINK_SLASH: Icon = Icon::new(Style::Solid, "link-slash", '\u{f127}', "\u{f127}");
    /// `fa-solid fa-lira-sign`.
    pub const LIRA_SIGN: Icon = Icon::new(Style::Solid, "lira-sign", '\u{f195}', "\u{f195}");
    /// `fa-solid fa-list`.
    pub const LIST: Icon = Icon::new(Style::Solid, "list", '\u{f03a}', "\u{f03a}");
    /// `fa-solid fa-list-1-2`.
    pub const LIST_1_2: Icon = Icon::new(Style::Solid, "list-1-2", '\u{f0cb}', "\u{f0cb}");
    /// `fa-solid fa-list-alt`.
    pub const LIST_ALT: Icon = Icon::new(Style::Solid, "list-alt", '\u{f022}', "\u{f022}");
    /// `fa-solid fa-list-check`.
    pub const LIST_CHECK: Icon = Icon::new(Style::Solid, "list-check", '\u{f0ae}', "\u{f0ae}");
    /// `fa-solid fa-list-dots`.
    pub const LIST_DOTS: Icon = Icon::new(Style::Solid, "list-dots", '\u{f0ca}', "\u{f0ca}");
    /// `fa-solid fa-list-numeric`.
    pub const LIST_NUMERIC: Icon = Icon::new(Style::Solid, "list-numeric", '\u{f0cb}', "\u{f0cb}");
    /// `fa-solid fa-list-ol`.
    pub const LIST_OL: Icon = Icon::new(Style::Solid, "list-ol", '\u{f0cb}', "\u{f0cb}");
    /// `fa-solid fa-list-squares`.
    pub const LIST_SQUARES: Icon = Icon::new(Style::Solid, "list-squares", '\u{f03a}', "\u{f03a}");
    /// `fa-solid fa-list-ul`.
    pub const LIST_UL: Icon = Icon::new(Style::Solid, "list-ul", '\u{f0ca}', "\u{f0ca}");
    /// `fa-solid fa-litecoin-sign`.
    pub const LITECOIN_SIGN: Icon =
        Icon::new(Style::Solid, "litecoin-sign", '\u{e1d3}', "\u{e1d3}");
    /// `fa-solid fa-location`.
    pub const LOCATION: Icon = Icon::new(Style::Solid, "location", '\u{f601}', "\u{f601}");
    /// `fa-solid fa-location-arrow`.
    pub const LOCATION_ARROW: Icon =
        Icon::new(Style::Solid, "location-arrow", '\u{f124}', "\u{f124}");
    /// `fa-solid fa-location-crosshairs`.
    pub const LOCATION_CROSSHAIRS: Icon =
        Icon::new(Style::Solid, "location-crosshairs", '\u{f601}', "\u{f601}");
    /// `fa-solid fa-location-dot`.
    pub const LOCATION_DOT: Icon = Icon::new(Style::Solid, "location-dot", '\u{f3c5}', "\u{f3c5}");
    /// `fa-solid fa-location-pin`.
    pub const LOCATION_PIN: Icon = Icon::new(Style::Solid, "location-pin", '\u{f041}', "\u{f041}");
    /// `fa-solid fa-location-pin-lock`.
    pub const LOCATION_PIN_LOCK: Icon =
        Icon::new(Style::Solid, "location-pin-lock", '\u{e51f}', "\u{e51f}");
    /// `fa-solid fa-lock`.
    pub const LOCK: Icon = Icon::new(Style::Solid, "lock", '\u{f023}', "\u{f023}");
    /// `fa-solid fa-lock-open`.
    pub const LOCK_OPEN: Icon = Icon::new(Style::Solid, "lock-open", '\u{f3c1}', "\u{f3c1}");
    /// `fa-solid fa-locust`.
    pub const LOCUST: Icon = Icon::new(Style::Solid, "locust", '\u{e520}', "\u{e520}");
    /// `fa-solid fa-long-arrow-alt-down`.
    pub const LONG_ARROW_ALT_DOWN: Icon =
        Icon::new(Style::Solid, "long-arrow-alt-down", '\u{f309}', "\u{f309}");
    /// `fa-solid fa-long-arrow-alt-left`.
    pub const LONG_ARROW_ALT_LEFT: Icon =
        Icon::new(Style::Solid, "long-arrow-alt-left", '\u{f30a}', "\u{f30a}");
    /// `fa-solid fa-long-arrow-alt-right`.
    pub const LONG_ARROW_ALT_RIGHT: Icon =
        Icon::new(Style::Solid, "long-arrow-alt-right", '\u{f30b}', "\u{f30b}");
    /// `fa-solid fa-long-arrow-alt-up`.
    pub const LONG_ARROW_ALT_UP: Icon =
        Icon::new(Style::Solid, "long-arrow-alt-up", '\u{f30c}', "\u{f30c}");
    /// `fa-solid fa-long-arrow-down`.
    pub const LONG_ARROW_DOWN: Icon =
        Icon::new(Style::Solid, "long-arrow-down", '\u{f175}', "\u{f175}");
    /// `fa-solid fa-long-arrow-left`.
    pub const LONG_ARROW_LEFT: Icon =
        Icon::new(Style::Solid, "long-arrow-left", '\u{f177}', "\u{f177}");
    /// `fa-solid fa-long-arrow-right`.
    pub const LONG_ARROW_RIGHT: Icon =
        Icon::new(Style::Solid, "long-arrow-right", '\u{f178}', "\u{f178}");
    /// `fa-solid fa-long-arrow-up`.
    pub const LONG_ARROW_UP: Icon =
        Icon::new(Style::Solid, "long-arrow-up", '\u{f176}', "\u{f176}");
    /// `fa-solid fa-lotus`.
    pub const LOTUS: Icon = Icon::new(Style::Solid, "lotus", '\u{f5bb}', "\u{f5bb}");
    /// `fa-solid fa-low-vision`.
    pub const LOW_VISION: Icon = Icon::new(Style::Solid, "low-vision", '\u{f2a8}', "\u{f2a8}");
    /// `fa-solid fa-luggage-cart`.
    pub const LUGGAGE_CART: Icon = Icon::new(Style::Solid, "luggage-cart", '\u{f59d}', "\u{f59d}");
    /// `fa-solid fa-lungs`.
    pub const LUNGS: Icon = Icon::new(Style::Solid, "lungs", '\u{f604}', "\u{f604}");
    /// `fa-solid fa-lungs-virus`.
    pub const LUNGS_VIRUS: Icon = Icon::new(Style::Solid, "lungs-virus", '\u{e067}', "\u{e067}");
    /// `fa-solid fa-m`.
    pub const M: Icon = Icon::new(Style::Solid, "m", '\u{4d}', "\u{4d}");
    /// `fa-solid fa-magic`.
    pub const MAGIC: Icon = Icon::new(Style::Solid, "magic", '\u{f0d0}', "\u{f0d0}");
    /// `fa-solid fa-magic-wand-sparkles`.
    pub const MAGIC_WAND_SPARKLES: Icon =
        Icon::new(Style::Solid, "magic-wand-sparkles", '\u{e2ca}', "\u{e2ca}");
    /// `fa-solid fa-magnet`.
    pub const MAGNET: Icon = Icon::new(Style::Solid, "magnet", '\u{f076}', "\u{f076}");
    /// `fa-solid fa-magnifying-glass`.
    pub const MAGNIFYING_GLASS: Icon =
        Icon::new(Style::Solid, "magnifying-glass", '\u{f002}', "\u{f002}");
    /// `fa-solid fa-magnifying-glass-arrow-right`.
    pub const MAGNIFYING_GLASS_ARROW_RIGHT: Icon = Icon::new(
        Style::Solid,
        "magnifying-glass-arrow-right",
        '\u{e521}',
        "\u{e521}",
    );
    /// `fa-solid fa-magnifying-glass-chart`.
    pub const MAGNIFYING_GLASS_CHART: Icon = Icon::new(
        Style::Solid,
        "magnifying-glass-chart",
        '\u{e522}',
        "\u{e522}",
    );
    /// `fa-solid fa-magnifying-glass-dollar`.
    pub const MAGNIFYING_GLASS_DOLLAR: Icon = Icon::new(
        Style::Solid,
        "magnifying-glass-dollar",
        '\u{f688}',
        "\u{f688}",
    );
    /// `fa-solid fa-magnifying-glass-location`.
    pub const MAGNIFYING_GLASS_LOCATION: Icon = Icon::new(
        Style::Solid,
        "magnifying-glass-location",
        '\u{f689}',
        "\u{f689}",
    );
    /// `fa-solid fa-magnifying-glass-minus`.
    pub const MAGNIFYING_GLASS_MINUS: Icon = Icon::new(
        Style::Solid,
        "magnifying-glass-minus",
        '\u{f010}',
        "\u{f010}",
    );
    /// `fa-solid fa-magnifying-glass-plus`.
    pub const MAGNIFYING_GLASS_PLUS: Icon = Icon::new(
        Style::Solid,
        "magnifying-glass-plus",
        '\u{f00e}',
        "\u{f00e}",
    );
    /// `fa-solid fa-mail-bulk`.
    pub const MAIL_BULK: Icon = Icon::new(Style::Solid, "mail-bulk", '\u{f674}', "\u{f674}");
    /// `fa-solid fa-mail-forward`.
    pub const MAIL_FORWARD: Icon = Icon::new(Style::Solid, "mail-forward", '\u{f064}', "\u{f064}");
    /// `fa-solid fa-mail-reply`.
    pub const MAIL_REPLY: Icon = Icon::new(Style::Solid, "mail-reply", '\u{f3e5}', "\u{f3e5}");
    /// `fa-solid fa-mail-reply-all`.
    pub const MAIL_REPLY_ALL: Icon =
        Icon::new(Style::Solid, "mail-reply-all", '\u{f122}', "\u{f122}");
    /// `fa-solid fa-male`.
    pub const MALE: Icon = Icon::new(Style::Solid, "male", '\u{f183}', "\u{f183}");
    /// `fa-solid fa-manat-sign`.
    pub const MANAT_SIGN: Icon = Icon::new(Style::Solid, "manat-sign", '\u{e1d5}', "\u{e1d5}");
    /// `fa-solid fa-map`.
    pub const MAP: Icon = Icon::new(Style::Solid, "map", '\u{f279}', "\u{f279}");
    /// `fa-solid fa-map-location`.
    pub const MAP_LOCATION: Icon = Icon::new(Style::Solid, "map-location", '\u{f59f}', "\u{f59f}");
    /// `fa-solid fa-map-location-dot`.
    pub const MAP_LOCATION_DOT: Icon =
        Icon::new(Style::Solid, "map-location-dot", '\u{f5a0}', "\u{f5a0}");
    /// `fa-solid fa-map-marked`.
    pub const MAP_MARKED: Icon = Icon::new(Style::Solid, "map-marked", '\u{f59f}', "\u{f59f}");
    /// `fa-solid fa-map-marked-alt`.
    pub const MAP_MARKED_ALT: Icon =
        Icon::new(Style::Solid, "map-marked-alt", '\u{f5a0}', "\u{f5a0}");
    /// `fa-solid fa-map-marker`.
    pub const MAP_MARKER: Icon = Icon::new(Style::Solid, "map-marker", '\u{f041}', "\u{f041}");
    /// `fa-solid fa-map-marker-alt`.
    pub const MAP_MARKER_ALT: Icon =
        Icon::new(Style::Solid, "map-marker-alt", '\u{f3c5}', "\u{f3c5}");
    /// `fa-solid fa-map-pin`.
    pub const MAP_PIN: Icon = Icon::new(Style::Solid, "map-pin", '\u{f276}', "\u{f276}");
    /// `fa-solid fa-map-signs`.
    pub const MAP_SIGNS: Icon = Icon::new(Style::Solid, "map-signs", '\u{f277}', "\u{f277}");
    /// `fa-solid fa-marker`.
    pub const MARKER: Icon = Icon::new(Style::Solid, "marker", '\u{f5a1}', "\u{f5a1}");
    /// `fa-solid fa-mars`.
    pub const MARS: Icon = Icon::new(Style::Solid, "mars", '\u{f222}', "\u{f222}");
    /// `fa-solid fa-mars-and-venus`.
    pub const MARS_AND_VENUS: Icon =
        Icon::new(Style::Solid, "mars-and-venus", '\u{f224}', "\u{f224}");
    /// `fa-solid fa-mars-and-venus-burst`.
    pub const MARS_AND_VENUS_BURST: Icon =
        Icon::new(Style::Solid, "mars-and-venus-burst", '\u{e523}', "\u{e523}");
    /// `fa-solid fa-mars-double`.
    pub const MARS_DOUBLE: Icon = Icon::new(Style::Solid, "mars-double", '\u{f227}', "\u{f227}");
    /// `fa-solid fa-mars-stroke`.
    pub const MARS_STROKE: Icon = Icon::new(Style::Solid, "mars-stroke", '\u{f229}', "\u{f229}");
    /// `fa-solid fa-mars-stroke-h`.
    pub const MARS_STROKE_H: Icon =
        Icon::new(Style::Solid, "mars-stroke-h", '\u{f22b}', "\u{f22b}");
    /// `fa-solid fa-mars-stroke-right`.
    pub const MARS_STROKE_RIGHT: Icon =
        Icon::new(Style::Solid, "mars-stroke-right", '\u{f22b}', "\u{f22b}");
    /// `fa-solid fa-mars-stroke-up`.
    pub const MARS_STROKE_UP: Icon =
        Icon::new(Style::Solid, "mars-stroke-up", '\u{f22a}', "\u{f22a}");
    /// `fa-solid fa-mars-stroke-v`.
    pub const MARS_STROKE_V: Icon =
        Icon::new(Style::Solid, "mars-stroke-v", '\u{f22a}', "\u{f22a}");
    /// `fa-solid fa-martini-glass`.
    pub const MARTINI_GLASS: Icon =
        Icon::new(Style::Solid, "martini-glass", '\u{f57b}', "\u{f57b}");
    /// `fa-solid fa-martini-glass-citrus`.
    pub const MARTINI_GLASS_CITRUS: Icon =
        Icon::new(Style::Solid, "martini-glass-citrus", '\u{f561}', "\u{f561}");
    /// `fa-solid fa-martini-glass-empty`.
    pub const MARTINI_GLASS_EMPTY: Icon =
        Icon::new(Style::Solid, "martini-glass-empty", '\u{f000}', "\u{f000}");
    /// `fa-solid fa-mask`.
    pub const MASK: Icon = Icon::new(Style::Solid, "mask", '\u{f6fa}', "\u{f6fa}");
    /// `fa-solid fa-mask-face`.
    pub const MASK_FACE: Icon = Icon::new(Style::Solid, "mask-face", '\u{e1d7}', "\u{e1d7}");
    /// `fa-solid fa-mask-ventilator`.
    pub const MASK_VENTILATOR: Icon =
        Icon::new(Style::Solid, "mask-ventilator", '\u{e524}', "\u{e524}");
    /// `fa-solid fa-masks-theater`.
    pub const MASKS_THEATER: Icon =
        Icon::new(Style::Solid, "masks-theater", '\u{f630}', "\u{f630}");
    /// `fa-solid fa-mattress-pillow`.
    pub const MATTRESS_PILLOW: Icon =
        Icon::new(Style::Solid, "mattress-pillow", '\u{e525}', "\u{e525}");
    /// `fa-solid fa-maximize`.
    pub const MAXIMIZE: Icon = Icon::new(Style::Solid, "maximize", '\u{f31e}', "\u{f31e}");
    /// `fa-solid fa-medal`.
    pub const MEDAL: Icon = Icon::new(Style::Solid, "medal", '\u{f5a2}', "\u{f5a2}");
    /// `fa-solid fa-medkit`.
    pub const MEDKIT: Icon = Icon::new(Style::Solid, "medkit", '\u{f0fa}', "\u{f0fa}");
    /// `fa-solid fa-meh`.
    pub const MEH: Icon = Icon::new(Style::Solid, "meh", '\u{f11a}', "\u{f11a}");
    /// `fa-solid fa-meh-blank`.
    pub const MEH_BLANK: Icon = Icon::new(Style::Solid, "meh-blank", '\u{f5a4}', "\u{f5a4}");
    /// `fa-solid fa-meh-rolling-eyes`.
    pub const MEH_ROLLING_EYES: Icon =
        Icon::new(Style::Solid, "meh-rolling-eyes", '\u{f5a5}', "\u{f5a5}");
    /// `fa-solid fa-memory`.
    pub const MEMORY: Icon = Icon::new(Style::Solid, "memory", '\u{f538}', "\u{f538}");
    /// `fa-solid fa-menorah`.
    pub const MENORAH: Icon = Icon::new(Style::Solid, "menorah", '\u{f676}', "\u{f676}");
    /// `fa-solid fa-mercury`.
    pub const MERCURY: Icon = Icon::new(Style::Solid, "mercury", '\u{f223}', "\u{f223}");
    /// `fa-solid fa-message`.
    pub const MESSAGE: Icon = Icon::new(Style::Solid, "message", '\u{f27a}', "\u{f27a}");
    /// `fa-solid fa-meteor`.
    pub const METEOR: Icon = Icon::new(Style::Solid, "meteor", '\u{f753}', "\u{f753}");
    /// `fa-solid fa-microchip`.
    pub const MICROCHIP: Icon = Icon::new(Style::Solid, "microchip", '\u{f2db}', "\u{f2db}");
    /// `fa-solid fa-microphone`.
    pub const MICROPHONE: Icon = Icon::new(Style::Solid, "microphone", '\u{f130}', "\u{f130}");
    /// `fa-solid fa-microphone-alt`.
    pub const MICROPHONE_ALT: Icon =
        Icon::new(Style::Solid, "microphone-alt", '\u{f3c9}', "\u{f3c9}");
    /// `fa-solid fa-microphone-alt-slash`.
    pub const MICROPHONE_ALT_SLASH: Icon =
        Icon::new(Style::Solid, "microphone-alt-slash", '\u{f539}', "\u{f539}");
    /// `fa-solid fa-microphone-lines`.
    pub const MICROPHONE_LINES: Icon =
        Icon::new(Style::Solid, "microphone-lines", '\u{f3c9}', "\u{f3c9}");
    /// `fa-solid fa-microphone-lines-slash`.
    pub const MICROPHONE_LINES_SLASH: Icon = Icon::new(
        Style::Solid,
        "microphone-lines-slash",
        '\u{f539}',
        "\u{f539}",
    );
    /// `fa-solid fa-microphone-slash`.
    pub const MICROPHONE_SLASH: Icon =
        Icon::new(Style::Solid, "microphone-slash", '\u{f131}', "\u{f131}");
    /// `fa-solid fa-microscope`.
    pub const MICROSCOPE: Icon = Icon::new(Style::Solid, "microscope", '\u{f610}', "\u{f610}");
    /// `fa-solid fa-mill-sign`.
    pub const MILL_SIGN: Icon = Icon::new(Style::Solid, "mill-sign", '\u{e1ed}', "\u{e1ed}");
    /// `fa-solid fa-minimize`.
    pub const MINIMIZE: Icon = Icon::new(Style::Solid, "minimize", '\u{f78c}', "\u{f78c}");
    /// `fa-solid fa-minus`.
    pub const MINUS: Icon = Icon::new(Style::Solid, "minus", '\u{f068}', "\u{f068}");
    /// `fa-solid fa-minus-circle`.
    pub const MINUS_CIRCLE: Icon = Icon::new(Style::Solid, "minus-circle", '\u{f056}', "\u{f056}");
    /// `fa-solid fa-minus-square`.
    pub const MINUS_SQUARE: Icon = Icon::new(Style::Solid, "minus-square", '\u{f146}', "\u{f146}");
    /// `fa-solid fa-mitten`.
    pub const MITTEN: Icon = Icon::new(Style::Solid, "mitten", '\u{f7b5}', "\u{f7b5}");
    /// `fa-solid fa-mobile`.
    pub const MOBILE: Icon = Icon::new(Style::Solid, "mobile", '\u{f3ce}', "\u{f3ce}");
    /// `fa-solid fa-mobile-alt`.
    pub const MOBILE_ALT: Icon = Icon::new(Style::Solid, "mobile-alt", '\u{f3cd}', "\u{f3cd}");
    /// `fa-solid fa-mobile-android`.
    pub const MOBILE_ANDROID: Icon =
        Icon::new(Style::Solid, "mobile-android", '\u{f3ce}', "\u{f3ce}");
    /// `fa-solid fa-mobile-android-alt`.
    pub const MOBILE_ANDROID_ALT: Icon =
        Icon::new(Style::Solid, "mobile-android-alt", '\u{f3cf}', "\u{f3cf}");
    /// `fa-solid fa-mobile-button`.
    pub const MOBILE_BUTTON: Icon =
        Icon::new(Style::Solid, "mobile-button", '\u{f10b}', "\u{f10b}");
    /// `fa-solid fa-mobile-phone`.
    pub const MOBILE_PHONE: Icon = Icon::new(Style::Solid, "mobile-phone", '\u{f3ce}', "\u{f3ce}");
    /// `fa-solid fa-mobile-retro`.
    pub const MOBILE_RETRO: Icon = Icon::new(Style::Solid, "mobile-retro", '\u{e527}', "\u{e527}");
    /// `fa-solid fa-mobile-screen`.
    pub const MOBILE_SCREEN: Icon =
        Icon::new(Style::Solid, "mobile-screen", '\u{f3cf}', "\u{f3cf}");
    /// `fa-solid fa-mobile-screen-button`.
    pub const MOBILE_SCREEN_BUTTON: Icon =
        Icon::new(Style::Solid, "mobile-screen-button", '\u{f3cd}', "\u{f3cd}");
    /// `fa-solid fa-mobile-vibrate`.
    pub const MOBILE_VIBRATE: Icon =
        Icon::new(Style::Solid, "mobile-vibrate", '\u{e816}', "\u{e816}");
    /// `fa-solid fa-money-bill`.
    pub const MONEY_BILL: Icon = Icon::new(Style::Solid, "money-bill", '\u{f0d6}', "\u{f0d6}");
    /// `fa-solid fa-money-bill-1`.
    pub const MONEY_BILL_1: Icon = Icon::new(Style::Solid, "money-bill-1", '\u{f3d1}', "\u{f3d1}");
    /// `fa-solid fa-money-bill-1-wave`.
    pub const MONEY_BILL_1_WAVE: Icon =
        Icon::new(Style::Solid, "money-bill-1-wave", '\u{f53b}', "\u{f53b}");
    /// `fa-solid fa-money-bill-alt`.
    pub const MONEY_BILL_ALT: Icon =
        Icon::new(Style::Solid, "money-bill-alt", '\u{f3d1}', "\u{f3d1}");
    /// `fa-solid fa-money-bill-transfer`.
    pub const MONEY_BILL_TRANSFER: Icon =
        Icon::new(Style::Solid, "money-bill-transfer", '\u{e528}', "\u{e528}");
    /// `fa-solid fa-money-bill-trend-up`.
    pub const MONEY_BILL_TREND_UP: Icon =
        Icon::new(Style::Solid, "money-bill-trend-up", '\u{e529}', "\u{e529}");
    /// `fa-solid fa-money-bill-wave`.
    pub const MONEY_BILL_WAVE: Icon =
        Icon::new(Style::Solid, "money-bill-wave", '\u{f53a}', "\u{f53a}");
    /// `fa-solid fa-money-bill-wave-alt`.
    pub const MONEY_BILL_WAVE_ALT: Icon =
        Icon::new(Style::Solid, "money-bill-wave-alt", '\u{f53b}', "\u{f53b}");
    /// `fa-solid fa-money-bill-wheat`.
    pub const MONEY_BILL_WHEAT: Icon =
        Icon::new(Style::Solid, "money-bill-wheat", '\u{e52a}', "\u{e52a}");
    /// `fa-solid fa-money-bills`.
    pub const MONEY_BILLS: Icon = Icon::new(Style::Solid, "money-bills", '\u{e1f3}', "\u{e1f3}");
    /// `fa-solid fa-money-check`.
    pub const MONEY_CHECK: Icon = Icon::new(Style::Solid, "money-check", '\u{f53c}', "\u{f53c}");
    /// `fa-solid fa-money-check-alt`.
    pub const MONEY_CHECK_ALT: Icon =
        Icon::new(Style::Solid, "money-check-alt", '\u{f53d}', "\u{f53d}");
    /// `fa-solid fa-money-check-dollar`.
    pub const MONEY_CHECK_DOLLAR: Icon =
        Icon::new(Style::Solid, "money-check-dollar", '\u{f53d}', "\u{f53d}");
    /// `fa-solid fa-monument`.
    pub const MONUMENT: Icon = Icon::new(Style::Solid, "monument", '\u{f5a6}', "\u{f5a6}");
    /// `fa-solid fa-moon`.
    pub const MOON: Icon = Icon::new(Style::Solid, "moon", '\u{f186}', "\u{f186}");
    /// `fa-solid fa-mortar-board`.
    pub const MORTAR_BOARD: Icon = Icon::new(Style::Solid, "mortar-board", '\u{f19d}', "\u{f19d}");
    /// `fa-solid fa-mortar-pestle`.
    pub const MORTAR_PESTLE: Icon =
        Icon::new(Style::Solid, "mortar-pestle", '\u{f5a7}', "\u{f5a7}");
    /// `fa-solid fa-mosque`.
    pub const MOSQUE: Icon = Icon::new(Style::Solid, "mosque", '\u{f678}', "\u{f678}");
    /// `fa-solid fa-mosquito`.
    pub const MOSQUITO: Icon = Icon::new(Style::Solid, "mosquito", '\u{e52b}', "\u{e52b}");
    /// `fa-solid fa-mosquito-net`.
    pub const MOSQUITO_NET: Icon = Icon::new(Style::Solid, "mosquito-net", '\u{e52c}', "\u{e52c}");
    /// `fa-solid fa-motorcycle`.
    pub const MOTORCYCLE: Icon = Icon::new(Style::Solid, "motorcycle", '\u{f21c}', "\u{f21c}");
    /// `fa-solid fa-mound`.
    pub const MOUND: Icon = Icon::new(Style::Solid, "mound", '\u{e52d}', "\u{e52d}");
    /// `fa-solid fa-mountain`.
    pub const MOUNTAIN: Icon = Icon::new(Style::Solid, "mountain", '\u{f6fc}', "\u{f6fc}");
    /// `fa-solid fa-mountain-city`.
    pub const MOUNTAIN_CITY: Icon =
        Icon::new(Style::Solid, "mountain-city", '\u{e52e}', "\u{e52e}");
    /// `fa-solid fa-mountain-sun`.
    pub const MOUNTAIN_SUN: Icon = Icon::new(Style::Solid, "mountain-sun", '\u{e52f}', "\u{e52f}");
    /// `fa-solid fa-mouse`.
    pub const MOUSE: Icon = Icon::new(Style::Solid, "mouse", '\u{f8cc}', "\u{f8cc}");
    /// `fa-solid fa-mouse-pointer`.
    pub const MOUSE_POINTER: Icon =
        Icon::new(Style::Solid, "mouse-pointer", '\u{f245}', "\u{f245}");
    /// `fa-solid fa-mug-hot`.
    pub const MUG_HOT: Icon = Icon::new(Style::Solid, "mug-hot", '\u{f7b6}', "\u{f7b6}");
    /// `fa-solid fa-mug-saucer`.
    pub const MUG_SAUCER: Icon = Icon::new(Style::Solid, "mug-saucer", '\u{f0f4}', "\u{f0f4}");
    /// `fa-solid fa-multiply`.
    pub const MULTIPLY: Icon = Icon::new(Style::Solid, "multiply", '\u{f00d}', "\u{f00d}");
    /// `fa-solid fa-museum`.
    pub const MUSEUM: Icon = Icon::new(Style::Solid, "museum", '\u{f19c}', "\u{f19c}");
    /// `fa-solid fa-music`.
    pub const MUSIC: Icon = Icon::new(Style::Solid, "music", '\u{f001}', "\u{f001}");
    /// `fa-solid fa-n`.
    pub const N: Icon = Icon::new(Style::Solid, "n", '\u{4e}', "\u{4e}");
    /// `fa-solid fa-naira-sign`.
    pub const NAIRA_SIGN: Icon = Icon::new(Style::Solid, "naira-sign", '\u{e1f6}', "\u{e1f6}");
    /// `fa-solid fa-navicon`.
    pub const NAVICON: Icon = Icon::new(Style::Solid, "navicon", '\u{f0c9}', "\u{f0c9}");
    /// `fa-solid fa-network-wired`.
    pub const NETWORK_WIRED: Icon =
        Icon::new(Style::Solid, "network-wired", '\u{f6ff}', "\u{f6ff}");
    /// `fa-solid fa-neuter`.
    pub const NEUTER: Icon = Icon::new(Style::Solid, "neuter", '\u{f22c}', "\u{f22c}");
    /// `fa-solid fa-newspaper`.
    pub const NEWSPAPER: Icon = Icon::new(Style::Solid, "newspaper", '\u{f1ea}', "\u{f1ea}");
    /// `fa-solid fa-non-binary`.
    pub const NON_BINARY: Icon = Icon::new(Style::Solid, "non-binary", '\u{e807}', "\u{e807}");
    /// `fa-solid fa-not-equal`.
    pub const NOT_EQUAL: Icon = Icon::new(Style::Solid, "not-equal", '\u{f53e}', "\u{f53e}");
    /// `fa-solid fa-notdef`.
    pub const NOTDEF: Icon = Icon::new(Style::Solid, "notdef", '\u{e1fe}', "\u{e1fe}");
    /// `fa-solid fa-note-sticky`.
    pub const NOTE_STICKY: Icon = Icon::new(Style::Solid, "note-sticky", '\u{f249}', "\u{f249}");
    /// `fa-solid fa-notes-medical`.
    pub const NOTES_MEDICAL: Icon =
        Icon::new(Style::Solid, "notes-medical", '\u{f481}', "\u{f481}");
    /// `fa-solid fa-o`.
    pub const O: Icon = Icon::new(Style::Solid, "o", '\u{4f}', "\u{4f}");
    /// `fa-solid fa-object-group`.
    pub const OBJECT_GROUP: Icon = Icon::new(Style::Solid, "object-group", '\u{f247}', "\u{f247}");
    /// `fa-solid fa-object-ungroup`.
    pub const OBJECT_UNGROUP: Icon =
        Icon::new(Style::Solid, "object-ungroup", '\u{f248}', "\u{f248}");
    /// `fa-solid fa-octagon`.
    pub const OCTAGON: Icon = Icon::new(Style::Solid, "octagon", '\u{f306}', "\u{f306}");
    /// `fa-solid fa-oil-can`.
    pub const OIL_CAN: Icon = Icon::new(Style::Solid, "oil-can", '\u{f613}', "\u{f613}");
    /// `fa-solid fa-oil-well`.
    pub const OIL_WELL: Icon = Icon::new(Style::Solid, "oil-well", '\u{e532}', "\u{e532}");
    /// `fa-solid fa-om`.
    pub const OM: Icon = Icon::new(Style::Solid, "om", '\u{f679}', "\u{f679}");
    /// `fa-solid fa-otter`.
    pub const OTTER: Icon = Icon::new(Style::Solid, "otter", '\u{f700}', "\u{f700}");
    /// `fa-solid fa-outdent`.
    pub const OUTDENT: Icon = Icon::new(Style::Solid, "outdent", '\u{f03b}', "\u{f03b}");
    /// `fa-solid fa-p`.
    pub const P: Icon = Icon::new(Style::Solid, "p", '\u{50}', "\u{50}");
    /// `fa-solid fa-pager`.
    pub const PAGER: Icon = Icon::new(Style::Solid, "pager", '\u{f815}', "\u{f815}");
    /// `fa-solid fa-paint-brush`.
    pub const PAINT_BRUSH: Icon = Icon::new(Style::Solid, "paint-brush", '\u{f1fc}', "\u{f1fc}");
    /// `fa-solid fa-paint-roller`.
    pub const PAINT_ROLLER: Icon = Icon::new(Style::Solid, "paint-roller", '\u{f5aa}', "\u{f5aa}");
    /// `fa-solid fa-paintbrush`.
    pub const PAINTBRUSH: Icon = Icon::new(Style::Solid, "paintbrush", '\u{f1fc}', "\u{f1fc}");
    /// `fa-solid fa-palette`.
    pub const PALETTE: Icon = Icon::new(Style::Solid, "palette", '\u{f53f}', "\u{f53f}");
    /// `fa-solid fa-pallet`.
    pub const PALLET: Icon = Icon::new(Style::Solid, "pallet", '\u{f482}', "\u{f482}");
    /// `fa-solid fa-panorama`.
    pub const PANORAMA: Icon = Icon::new(Style::Solid, "panorama", '\u{e209}', "\u{e209}");
    /// `fa-solid fa-paper-plane`.
    pub const PAPER_PLANE: Icon = Icon::new(Style::Solid, "paper-plane", '\u{f1d8}', "\u{f1d8}");
    /// `fa-solid fa-paperclip`.
    pub const PAPERCLIP: Icon = Icon::new(Style::Solid, "paperclip", '\u{f0c6}', "\u{f0c6}");
    /// `fa-solid fa-parachute-box`.
    pub const PARACHUTE_BOX: Icon =
        Icon::new(Style::Solid, "parachute-box", '\u{f4cd}', "\u{f4cd}");
    /// `fa-solid fa-paragraph`.
    pub const PARAGRAPH: Icon = Icon::new(Style::Solid, "paragraph", '\u{f1dd}', "\u{f1dd}");
    /// `fa-solid fa-parking`.
    pub const PARKING: Icon = Icon::new(Style::Solid, "parking", '\u{f540}', "\u{f540}");
    /// `fa-solid fa-passport`.
    pub const PASSPORT: Icon = Icon::new(Style::Solid, "passport", '\u{f5ab}', "\u{f5ab}");
    /// `fa-solid fa-pastafarianism`.
    pub const PASTAFARIANISM: Icon =
        Icon::new(Style::Solid, "pastafarianism", '\u{f67b}', "\u{f67b}");
    /// `fa-solid fa-paste`.
    pub const PASTE: Icon = Icon::new(Style::Solid, "paste", '\u{f0ea}', "\u{f0ea}");
    /// `fa-solid fa-pause`.
    pub const PAUSE: Icon = Icon::new(Style::Solid, "pause", '\u{f04c}', "\u{f04c}");
    /// `fa-solid fa-pause-circle`.
    pub const PAUSE_CIRCLE: Icon = Icon::new(Style::Solid, "pause-circle", '\u{f28b}', "\u{f28b}");
    /// `fa-solid fa-paw`.
    pub const PAW: Icon = Icon::new(Style::Solid, "paw", '\u{f1b0}', "\u{f1b0}");
    /// `fa-solid fa-peace`.
    pub const PEACE: Icon = Icon::new(Style::Solid, "peace", '\u{f67c}', "\u{f67c}");
    /// `fa-solid fa-pen`.
    pub const PEN: Icon = Icon::new(Style::Solid, "pen", '\u{f304}', "\u{f304}");
    /// `fa-solid fa-pen-alt`.
    pub const PEN_ALT: Icon = Icon::new(Style::Solid, "pen-alt", '\u{f305}', "\u{f305}");
    /// `fa-solid fa-pen-clip`.
    pub const PEN_CLIP: Icon = Icon::new(Style::Solid, "pen-clip", '\u{f305}', "\u{f305}");
    /// `fa-solid fa-pen-fancy`.
    pub const PEN_FANCY: Icon = Icon::new(Style::Solid, "pen-fancy", '\u{f5ac}', "\u{f5ac}");
    /// `fa-solid fa-pen-nib`.
    pub const PEN_NIB: Icon = Icon::new(Style::Solid, "pen-nib", '\u{f5ad}', "\u{f5ad}");
    /// `fa-solid fa-pen-ruler`.
    pub const PEN_RULER: Icon = Icon::new(Style::Solid, "pen-ruler", '\u{f5ae}', "\u{f5ae}");
    /// `fa-solid fa-pen-square`.
    pub const PEN_SQUARE: Icon = Icon::new(Style::Solid, "pen-square", '\u{f14b}', "\u{f14b}");
    /// `fa-solid fa-pen-to-square`.
    pub const PEN_TO_SQUARE: Icon =
        Icon::new(Style::Solid, "pen-to-square", '\u{f044}', "\u{f044}");
    /// `fa-solid fa-pencil`.
    pub const PENCIL: Icon = Icon::new(Style::Solid, "pencil", '\u{f303}', "\u{f303}");
    /// `fa-solid fa-pencil-alt`.
    pub const PENCIL_ALT: Icon = Icon::new(Style::Solid, "pencil-alt", '\u{f303}', "\u{f303}");
    /// `fa-solid fa-pencil-ruler`.
    pub const PENCIL_RULER: Icon = Icon::new(Style::Solid, "pencil-ruler", '\u{f5ae}', "\u{f5ae}");
    /// `fa-solid fa-pencil-square`.
    pub const PENCIL_SQUARE: Icon =
        Icon::new(Style::Solid, "pencil-square", '\u{f14b}', "\u{f14b}");
    /// `fa-solid fa-pentagon`.
    pub const PENTAGON: Icon = Icon::new(Style::Solid, "pentagon", '\u{e790}', "\u{e790}");
    /// `fa-solid fa-people-arrows`.
    pub const PEOPLE_ARROWS: Icon =
        Icon::new(Style::Solid, "people-arrows", '\u{e068}', "\u{e068}");
    /// `fa-solid fa-people-arrows-left-right`.
    pub const PEOPLE_ARROWS_LEFT_RIGHT: Icon = Icon::new(
        Style::Solid,
        "people-arrows-left-right",
        '\u{e068}',
        "\u{e068}",
    );
    /// `fa-solid fa-people-carry`.
    pub const PEOPLE_CARRY: Icon = Icon::new(Style::Solid, "people-carry", '\u{f4ce}', "\u{f4ce}");
    /// `fa-solid fa-people-carry-box`.
    pub const PEOPLE_CARRY_BOX: Icon =
        Icon::new(Style::Solid, "people-carry-box", '\u{f4ce}', "\u{f4ce}");
    /// `fa-solid fa-people-group`.
    pub const PEOPLE_GROUP: Icon = Icon::new(Style::Solid, "people-group", '\u{e533}', "\u{e533}");
    /// `fa-solid fa-people-line`.
    pub const PEOPLE_LINE: Icon = Icon::new(Style::Solid, "people-line", '\u{e534}', "\u{e534}");
    /// `fa-solid fa-people-pulling`.
    pub const PEOPLE_PULLING: Icon =
        Icon::new(Style::Solid, "people-pulling", '\u{e535}', "\u{e535}");
    /// `fa-solid fa-people-robbery`.
    pub const PEOPLE_ROBBERY: Icon =
        Icon::new(Style::Solid, "people-robbery", '\u{e536}', "\u{e536}");
    /// `fa-solid fa-people-roof`.
    pub const PEOPLE_ROOF: Icon = Icon::new(Style::Solid, "people-roof", '\u{e537}', "\u{e537}");
    /// `fa-solid fa-pepper-hot`.
    pub const PEPPER_HOT: Icon = Icon::new(Style::Solid, "pepper-hot", '\u{f816}', "\u{f816}");
    /// `fa-solid fa-percent`.
    pub const PERCENT: Icon = Icon::new(Style::Solid, "percent", '\u{25}', "\u{25}");
    /// `fa-solid fa-percentage`.
    pub const PERCENTAGE: Icon = Icon::new(Style::Solid, "percentage", '\u{25}', "\u{25}");
    /// `fa-solid fa-person`.
    pub const PERSON: Icon = Icon::new(Style::Solid, "person", '\u{f183}', "\u{f183}");
    /// `fa-solid fa-person-arrow-down-to-line`.
    pub const PERSON_ARROW_DOWN_TO_LINE: Icon = Icon::new(
        Style::Solid,
        "person-arrow-down-to-line",
        '\u{e538}',
        "\u{e538}",
    );
    /// `fa-solid fa-person-arrow-up-from-line`.
    pub const PERSON_ARROW_UP_FROM_LINE: Icon = Icon::new(
        Style::Solid,
        "person-arrow-up-from-line",
        '\u{e539}',
        "\u{e539}",
    );
    /// `fa-solid fa-person-biking`.
    pub const PERSON_BIKING: Icon =
        Icon::new(Style::Solid, "person-biking", '\u{f84a}', "\u{f84a}");
    /// `fa-solid fa-person-booth`.
    pub const PERSON_BOOTH: Icon = Icon::new(Style::Solid, "person-booth", '\u{f756}', "\u{f756}");
    /// `fa-solid fa-person-breastfeeding`.
    pub const PERSON_BREASTFEEDING: Icon =
        Icon::new(Style::Solid, "person-breastfeeding", '\u{e53a}', "\u{e53a}");
    /// `fa-solid fa-person-burst`.
    pub const PERSON_BURST: Icon = Icon::new(Style::Solid, "person-burst", '\u{e53b}', "\u{e53b}");
    /// `fa-solid fa-person-cane`.
    pub const PERSON_CANE: Icon = Icon::new(Style::Solid, "person-cane", '\u{e53c}', "\u{e53c}");
    /// `fa-solid fa-person-chalkboard`.
    pub const PERSON_CHALKBOARD: Icon =
        Icon::new(Style::Solid, "person-chalkboard", '\u{e53d}', "\u{e53d}");
    /// `fa-solid fa-person-circle-check`.
    pub const PERSON_CIRCLE_CHECK: Icon =
        Icon::new(Style::Solid, "person-circle-check", '\u{e53e}', "\u{e53e}");
    /// `fa-solid fa-person-circle-exclamation`.
    pub const PERSON_CIRCLE_EXCLAMATION: Icon = Icon::new(
        Style::Solid,
        "person-circle-exclamation",
        '\u{e53f}',
        "\u{e53f}",
    );
    /// `fa-solid fa-person-circle-minus`.
    pub const PERSON_CIRCLE_MINUS: Icon =
        Icon::new(Style::Solid, "person-circle-minus", '\u{e540}', "\u{e540}");
    /// `fa-solid fa-person-circle-plus`.
    pub const PERSON_CIRCLE_PLUS: Icon =
        Icon::new(Style::Solid, "person-circle-plus", '\u{e541}', "\u{e541}");
    /// `fa-solid fa-person-circle-question`.
    pub const PERSON_CIRCLE_QUESTION: Icon = Icon::new(
        Style::Solid,
        "person-circle-question",
        '\u{e542}',
        "\u{e542}",
    );
    /// `fa-solid fa-person-circle-xmark`.
    pub const PERSON_CIRCLE_XMARK: Icon =
        Icon::new(Style::Solid, "person-circle-xmark", '\u{e543}', "\u{e543}");
    /// `fa-solid fa-person-digging`.
    pub const PERSON_DIGGING: Icon =
        Icon::new(Style::Solid, "person-digging", '\u{f85e}', "\u{f85e}");
    /// `fa-solid fa-person-dots-from-line`.
    pub const PERSON_DOTS_FROM_LINE: Icon = Icon::new(
        Style::Solid,
        "person-dots-from-line",
        '\u{f470}',
        "\u{f470}",
    );
    /// `fa-solid fa-person-dress`.
    pub const PERSON_DRESS: Icon = Icon::new(Style::Solid, "person-dress", '\u{f182}', "\u{f182}");
    /// `fa-solid fa-person-dress-burst`.
    pub const PERSON_DRESS_BURST: Icon =
        Icon::new(Style::Solid, "person-dress-burst", '\u{e544}', "\u{e544}");
    /// `fa-solid fa-person-drowning`.
    pub const PERSON_DROWNING: Icon =
        Icon::new(Style::Solid, "person-drowning", '\u{e545}', "\u{e545}");
    /// `fa-solid fa-person-falling`.
    pub const PERSON_FALLING: Icon =
        Icon::new(Style::Solid, "person-falling", '\u{e546}', "\u{e546}");
    /// `fa-solid fa-person-falling-burst`.
    pub const PERSON_FALLING_BURST: Icon =
        Icon::new(Style::Solid, "person-falling-burst", '\u{e547}', "\u{e547}");
    /// `fa-solid fa-person-half-dress`.
    pub const PERSON_HALF_DRESS: Icon =
        Icon::new(Style::Solid, "person-half-dress", '\u{e548}', "\u{e548}");
    /// `fa-solid fa-person-harassing`.
    pub const PERSON_HARASSING: Icon =
        Icon::new(Style::Solid, "person-harassing", '\u{e549}', "\u{e549}");
    /// `fa-solid fa-person-hiking`.
    pub const PERSON_HIKING: Icon =
        Icon::new(Style::Solid, "person-hiking", '\u{f6ec}', "\u{f6ec}");
    /// `fa-solid fa-person-military-pointing`.
    pub const PERSON_MILITARY_POINTING: Icon = Icon::new(
        Style::Solid,
        "person-military-pointing",
        '\u{e54a}',
        "\u{e54a}",
    );
    /// `fa-solid fa-person-military-rifle`.
    pub const PERSON_MILITARY_RIFLE: Icon = Icon::new(
        Style::Solid,
        "person-military-rifle",
        '\u{e54b}',
        "\u{e54b}",
    );
    /// `fa-solid fa-person-military-to-person`.
    pub const PERSON_MILITARY_TO_PERSON: Icon = Icon::new(
        Style::Solid,
        "person-military-to-person",
        '\u{e54c}',
        "\u{e54c}",
    );
    /// `fa-solid fa-person-praying`.
    pub const PERSON_PRAYING: Icon =
        Icon::new(Style::Solid, "person-praying", '\u{f683}', "\u{f683}");
    /// `fa-solid fa-person-pregnant`.
    pub const PERSON_PREGNANT: Icon =
        Icon::new(Style::Solid, "person-pregnant", '\u{e31e}', "\u{e31e}");
    /// `fa-solid fa-person-rays`.
    pub const PERSON_RAYS: Icon = Icon::new(Style::Solid, "person-rays", '\u{e54d}', "\u{e54d}");
    /// `fa-solid fa-person-rifle`.
    pub const PERSON_RIFLE: Icon = Icon::new(Style::Solid, "person-rifle", '\u{e54e}', "\u{e54e}");
    /// `fa-solid fa-person-running`.
    pub const PERSON_RUNNING: Icon =
        Icon::new(Style::Solid, "person-running", '\u{f70c}', "\u{f70c}");
    /// `fa-solid fa-person-shelter`.
    pub const PERSON_SHELTER: Icon =
        Icon::new(Style::Solid, "person-shelter", '\u{e54f}', "\u{e54f}");
    /// `fa-solid fa-person-skating`.
    pub const PERSON_SKATING: Icon =
        Icon::new(Style::Solid, "person-skating", '\u{f7c5}', "\u{f7c5}");
    /// `fa-solid fa-person-skiing`.
    pub const PERSON_SKIING: Icon =
        Icon::new(Style::Solid, "person-skiing", '\u{f7c9}', "\u{f7c9}");
    /// `fa-solid fa-person-skiing-nordic`.
    pub const PERSON_SKIING_NORDIC: Icon =
        Icon::new(Style::Solid, "person-skiing-nordic", '\u{f7ca}', "\u{f7ca}");
    /// `fa-solid fa-person-snowboarding`.
    pub const PERSON_SNOWBOARDING: Icon =
        Icon::new(Style::Solid, "person-snowboarding", '\u{f7ce}', "\u{f7ce}");
    /// `fa-solid fa-person-swimming`.
    pub const PERSON_SWIMMING: Icon =
        Icon::new(Style::Solid, "person-swimming", '\u{f5c4}', "\u{f5c4}");
    /// `fa-solid fa-person-through-window`.
    pub const PERSON_THROUGH_WINDOW: Icon = Icon::new(
        Style::Solid,
        "person-through-window",
        '\u{e5a9}',
        "\u{e5a9}",
    );
    /// `fa-solid fa-person-walking`.
    pub const PERSON_WALKING: Icon =
        Icon::new(Style::Solid, "person-walking", '\u{f554}', "\u{f554}");
    /// `fa-solid fa-person-walking-arrow-loop-left`.
    pub const PERSON_WALKING_ARROW_LOOP_LEFT: Icon = Icon::new(
        Style::Solid,
        "person-walking-arrow-loop-left",
        '\u{e551}',
        "\u{e551}",
    );
    /// `fa-solid fa-person-walking-arrow-right`.
    pub const PERSON_WALKING_ARROW_RIGHT: Icon = Icon::new(
        Style::Solid,
        "person-walking-arrow-right",
        '\u{e552}',
        "\u{e552}",
    );
    /// `fa-solid fa-person-walking-dashed-line-arrow-right`.
    pub const PERSON_WALKING_DASHED_LINE_ARROW_RIGHT: Icon = Icon::new(
        Style::Solid,
        "person-walking-dashed-line-arrow-right",
        '\u{e553}',
        "\u{e553}",
    );
    /// `fa-solid fa-person-walking-luggage`.
    pub const PERSON_WALKING_LUGGAGE: Icon = Icon::new(
        Style::Solid,
        "person-walking-luggage",
        '\u{e554}',
        "\u{e554}",
    );
    /// `fa-solid fa-person-walking-with-cane`.
    pub const PERSON_WALKING_WITH_CANE: Icon = Icon::new(
        Style::Solid,
        "person-walking-with-cane",
        '\u{f29d}',
        "\u{f29d}",
    );
    /// `fa-solid fa-peseta-sign`.
    pub const PESETA_SIGN: Icon = Icon::new(Style::Solid, "peseta-sign", '\u{e221}', "\u{e221}");
    /// `fa-solid fa-peso-sign`.
    pub const PESO_SIGN: Icon = Icon::new(Style::Solid, "peso-sign", '\u{e222}', "\u{e222}");
    /// `fa-solid fa-phone`.
    pub const PHONE: Icon = Icon::new(Style::Solid, "phone", '\u{f095}', "\u{f095}");
    /// `fa-solid fa-phone-alt`.
    pub const PHONE_ALT: Icon = Icon::new(Style::Solid, "phone-alt", '\u{f879}', "\u{f879}");
    /// `fa-solid fa-phone-flip`.
    pub const PHONE_FLIP: Icon = Icon::new(Style::Solid, "phone-flip", '\u{f879}', "\u{f879}");
    /// `fa-solid fa-phone-slash`.
    pub const PHONE_SLASH: Icon = Icon::new(Style::Solid, "phone-slash", '\u{f3dd}', "\u{f3dd}");
    /// `fa-solid fa-phone-square`.
    pub const PHONE_SQUARE: Icon = Icon::new(Style::Solid, "phone-square", '\u{f098}', "\u{f098}");
    /// `fa-solid fa-phone-square-alt`.
    pub const PHONE_SQUARE_ALT: Icon =
        Icon::new(Style::Solid, "phone-square-alt", '\u{f87b}', "\u{f87b}");
    /// `fa-solid fa-phone-volume`.
    pub const PHONE_VOLUME: Icon = Icon::new(Style::Solid, "phone-volume", '\u{f2a0}', "\u{f2a0}");
    /// `fa-solid fa-photo-film`.
    pub const PHOTO_FILM: Icon = Icon::new(Style::Solid, "photo-film", '\u{f87c}', "\u{f87c}");
    /// `fa-solid fa-photo-video`.
    pub const PHOTO_VIDEO: Icon = Icon::new(Style::Solid, "photo-video", '\u{f87c}', "\u{f87c}");
    /// `fa-solid fa-picture-in-picture`.
    pub const PICTURE_IN_PICTURE: Icon =
        Icon::new(Style::Solid, "picture-in-picture", '\u{e80b}', "\u{e80b}");
    /// `fa-solid fa-pie-chart`.
    pub const PIE_CHART: Icon = Icon::new(Style::Solid, "pie-chart", '\u{f200}', "\u{f200}");
    /// `fa-solid fa-piggy-bank`.
    pub const PIGGY_BANK: Icon = Icon::new(Style::Solid, "piggy-bank", '\u{f4d3}', "\u{f4d3}");
    /// `fa-solid fa-pills`.
    pub const PILLS: Icon = Icon::new(Style::Solid, "pills", '\u{f484}', "\u{f484}");
    /// `fa-solid fa-ping-pong-paddle-ball`.
    pub const PING_PONG_PADDLE_BALL: Icon = Icon::new(
        Style::Solid,
        "ping-pong-paddle-ball",
        '\u{f45d}',
        "\u{f45d}",
    );
    /// `fa-solid fa-pisces`.
    pub const PISCES: Icon = Icon::new(Style::Solid, "pisces", '\u{e84c}', "\u{e84c}");
    /// `fa-solid fa-pizza-slice`.
    pub const PIZZA_SLICE: Icon = Icon::new(Style::Solid, "pizza-slice", '\u{f818}', "\u{f818}");
    /// `fa-solid fa-place-of-worship`.
    pub const PLACE_OF_WORSHIP: Icon =
        Icon::new(Style::Solid, "place-of-worship", '\u{f67f}', "\u{f67f}");
    /// `fa-solid fa-plane`.
    pub const PLANE: Icon = Icon::new(Style::Solid, "plane", '\u{f072}', "\u{f072}");
    /// `fa-solid fa-plane-arrival`.
    pub const PLANE_ARRIVAL: Icon =
        Icon::new(Style::Solid, "plane-arrival", '\u{f5af}', "\u{f5af}");
    /// `fa-solid fa-plane-circle-check`.
    pub const PLANE_CIRCLE_CHECK: Icon =
        Icon::new(Style::Solid, "plane-circle-check", '\u{e555}', "\u{e555}");
    /// `fa-solid fa-plane-circle-exclamation`.
    pub const PLANE_CIRCLE_EXCLAMATION: Icon = Icon::new(
        Style::Solid,
        "plane-circle-exclamation",
        '\u{e556}',
        "\u{e556}",
    );
    /// `fa-solid fa-plane-circle-xmark`.
    pub const PLANE_CIRCLE_XMARK: Icon =
        Icon::new(Style::Solid, "plane-circle-xmark", '\u{e557}', "\u{e557}");
    /// `fa-solid fa-plane-departure`.
    pub const PLANE_DEPARTURE: Icon =
        Icon::new(Style::Solid, "plane-departure", '\u{f5b0}', "\u{f5b0}");
    /// `fa-solid fa-plane-lock`.
    pub const PLANE_LOCK: Icon = Icon::new(Style::Solid, "plane-lock", '\u{e558}', "\u{e558}");
    /// `fa-solid fa-plane-slash`.
    pub const PLANE_SLASH: Icon = Icon::new(Style::Solid, "plane-slash", '\u{e069}', "\u{e069}");
    /// `fa-solid fa-plane-up`.
    pub const PLANE_UP: Icon = Icon::new(Style::Solid, "plane-up", '\u{e22d}', "\u{e22d}");
    /// `fa-solid fa-plant-wilt`.
    pub const PLANT_WILT: Icon = Icon::new(Style::Solid, "plant-wilt", '\u{e5aa}', "\u{e5aa}");
    /// `fa-solid fa-plate-wheat`.
    pub const PLATE_WHEAT: Icon = Icon::new(Style::Solid, "plate-wheat", '\u{e55a}', "\u{e55a}");
    /// `fa-solid fa-play`.
    pub const PLAY: Icon = Icon::new(Style::Solid, "play", '\u{f04b}', "\u{f04b}");
    /// `fa-solid fa-play-circle`.
    pub const PLAY_CIRCLE: Icon = Icon::new(Style::Solid, "play-circle", '\u{f144}', "\u{f144}");
    /// `fa-solid fa-plug`.
    pub const PLUG: Icon = Icon::new(Style::Solid, "plug", '\u{f1e6}', "\u{f1e6}");
    /// `fa-solid fa-plug-circle-bolt`.
    pub const PLUG_CIRCLE_BOLT: Icon =
        Icon::new(Style::Solid, "plug-circle-bolt", '\u{e55b}', "\u{e55b}");
    /// `fa-solid fa-plug-circle-check`.
    pub const PLUG_CIRCLE_CHECK: Icon =
        Icon::new(Style::Solid, "plug-circle-check", '\u{e55c}', "\u{e55c}");
    /// `fa-solid fa-plug-circle-exclamation`.
    pub const PLUG_CIRCLE_EXCLAMATION: Icon = Icon::new(
        Style::Solid,
        "plug-circle-exclamation",
        '\u{e55d}',
        "\u{e55d}",
    );
    /// `fa-solid fa-plug-circle-minus`.
    pub const PLUG_CIRCLE_MINUS: Icon =
        Icon::new(Style::Solid, "plug-circle-minus", '\u{e55e}', "\u{e55e}");
    /// `fa-solid fa-plug-circle-plus`.
    pub const PLUG_CIRCLE_PLUS: Icon =
        Icon::new(Style::Solid, "plug-circle-plus", '\u{e55f}', "\u{e55f}");
    /// `fa-solid fa-plug-circle-xmark`.
    pub const PLUG_CIRCLE_XMARK: Icon =
        Icon::new(Style::Solid, "plug-circle-xmark", '\u{e560}', "\u{e560}");
    /// `fa-solid fa-plus`.
    pub const PLUS: Icon = Icon::new(Style::Solid, "plus", '\u{2b}', "\u{2b}");
    /// `fa-solid fa-plus-circle`.
    pub const PLUS_CIRCLE: Icon = Icon::new(Style::Solid, "plus-circle", '\u{f055}', "\u{f055}");
    /// `fa-solid fa-plus-minus`.
    pub const PLUS_MINUS: Icon = Icon::new(Style::Solid, "plus-minus", '\u{e43c}', "\u{e43c}");
    /// `fa-solid fa-plus-square`.
    pub const PLUS_SQUARE: Icon = Icon::new(Style::Solid, "plus-square", '\u{f0fe}', "\u{f0fe}");
    /// `fa-solid fa-podcast`.
    pub const PODCAST: Icon = Icon::new(Style::Solid, "podcast", '\u{f2ce}', "\u{f2ce}");
    /// `fa-solid fa-poll`.
    pub const POLL: Icon = Icon::new(Style::Solid, "poll", '\u{f681}', "\u{f681}");
    /// `fa-solid fa-poll-h`.
    pub const POLL_H: Icon = Icon::new(Style::Solid, "poll-h", '\u{f682}', "\u{f682}");
    /// `fa-solid fa-poo`.
    pub const POO: Icon = Icon::new(Style::Solid, "poo", '\u{f2fe}', "\u{f2fe}");
    /// `fa-solid fa-poo-bolt`.
    pub const POO_BOLT: Icon = Icon::new(Style::Solid, "poo-bolt", '\u{f75a}', "\u{f75a}");
    /// `fa-solid fa-poo-storm`.
    pub const POO_STORM: Icon = Icon::new(Style::Solid, "poo-storm", '\u{f75a}', "\u{f75a}");
    /// `fa-solid fa-poop`.
    pub const POOP: Icon = Icon::new(Style::Solid, "poop", '\u{f619}', "\u{f619}");
    /// `fa-solid fa-portrait`.
    pub const PORTRAIT: Icon = Icon::new(Style::Solid, "portrait", '\u{f3e0}', "\u{f3e0}");
    /// `fa-solid fa-pound-sign`.
    pub const POUND_SIGN: Icon = Icon::new(Style::Solid, "pound-sign", '\u{f154}', "\u{f154}");
    /// `fa-solid fa-power-off`.
    pub const POWER_OFF: Icon = Icon::new(Style::Solid, "power-off", '\u{f011}', "\u{f011}");
    /// `fa-solid fa-pray`.
    pub const PRAY: Icon = Icon::new(Style::Solid, "pray", '\u{f683}', "\u{f683}");
    /// `fa-solid fa-praying-hands`.
    pub const PRAYING_HANDS: Icon =
        Icon::new(Style::Solid, "praying-hands", '\u{f684}', "\u{f684}");
    /// `fa-solid fa-prescription`.
    pub const PRESCRIPTION: Icon = Icon::new(Style::Solid, "prescription", '\u{f5b1}', "\u{f5b1}");
    /// `fa-solid fa-prescription-bottle`.
    pub const PRESCRIPTION_BOTTLE: Icon =
        Icon::new(Style::Solid, "prescription-bottle", '\u{f485}', "\u{f485}");
    /// `fa-solid fa-prescription-bottle-alt`.
    pub const PRESCRIPTION_BOTTLE_ALT: Icon = Icon::new(
        Style::Solid,
        "prescription-bottle-alt",
        '\u{f486}',
        "\u{f486}",
    );
    /// `fa-solid fa-prescription-bottle-medical`.
    pub const PRESCRIPTION_BOTTLE_MEDICAL: Icon = Icon::new(
        Style::Solid,
        "prescription-bottle-medical",
        '\u{f486}',
        "\u{f486}",
    );
    /// `fa-solid fa-print`.
    pub const PRINT: Icon = Icon::new(Style::Solid, "print", '\u{f02f}', "\u{f02f}");
    /// `fa-solid fa-procedures`.
    pub const PROCEDURES: Icon = Icon::new(Style::Solid, "procedures", '\u{f487}', "\u{f487}");
    /// `fa-solid fa-project-diagram`.
    pub const PROJECT_DIAGRAM: Icon =
        Icon::new(Style::Solid, "project-diagram", '\u{f542}', "\u{f542}");
    /// `fa-solid fa-pump-medical`.
    pub const PUMP_MEDICAL: Icon = Icon::new(Style::Solid, "pump-medical", '\u{e06a}', "\u{e06a}");
    /// `fa-solid fa-pump-soap`.
    pub const PUMP_SOAP: Icon = Icon::new(Style::Solid, "pump-soap", '\u{e06b}', "\u{e06b}");
    /// `fa-solid fa-puzzle-piece`.
    pub const PUZZLE_PIECE: Icon = Icon::new(Style::Solid, "puzzle-piece", '\u{f12e}', "\u{f12e}");
    /// `fa-solid fa-q`.
    pub const Q: Icon = Icon::new(Style::Solid, "q", '\u{51}', "\u{51}");
    /// `fa-solid fa-qrcode`.
    pub const QRCODE: Icon = Icon::new(Style::Solid, "qrcode", '\u{f029}', "\u{f029}");
    /// `fa-solid fa-question`.
    pub const QUESTION: Icon = Icon::new(Style::Solid, "question", '\u{3f}', "\u{3f}");
    /// `fa-solid fa-question-circle`.
    pub const QUESTION_CIRCLE: Icon =
        Icon::new(Style::Solid, "question-circle", '\u{f059}', "\u{f059}");
    /// `fa-solid fa-quidditch`.
    pub const QUIDDITCH: Icon = Icon::new(Style::Solid, "quidditch", '\u{f458}', "\u{f458}");
    /// `fa-solid fa-quidditch-broom-ball`.
    pub const QUIDDITCH_BROOM_BALL: Icon =
        Icon::new(Style::Solid, "quidditch-broom-ball", '\u{f458}', "\u{f458}");
    /// `fa-solid fa-quote-left`.
    pub const QUOTE_LEFT: Icon = Icon::new(Style::Solid, "quote-left", '\u{f10d}', "\u{f10d}");
    /// `fa-solid fa-quote-left-alt`.
    pub const QUOTE_LEFT_ALT: Icon =
        Icon::new(Style::Solid, "quote-left-alt", '\u{f10d}', "\u{f10d}");
    /// `fa-solid fa-quote-right`.
    pub const QUOTE_RIGHT: Icon = Icon::new(Style::Solid, "quote-right", '\u{f10e}', "\u{f10e}");
    /// `fa-solid fa-quote-right-alt`.
    pub const QUOTE_RIGHT_ALT: Icon =
        Icon::new(Style::Solid, "quote-right-alt", '\u{f10e}', "\u{f10e}");
    /// `fa-solid fa-quran`.
    pub const QURAN: Icon = Icon::new(Style::Solid, "quran", '\u{f687}', "\u{f687}");
    /// `fa-solid fa-r`.
    pub const R: Icon = Icon::new(Style::Solid, "r", '\u{52}', "\u{52}");
    /// `fa-solid fa-radiation`.
    pub const RADIATION: Icon = Icon::new(Style::Solid, "radiation", '\u{f7b9}', "\u{f7b9}");
    /// `fa-solid fa-radiation-alt`.
    pub const RADIATION_ALT: Icon =
        Icon::new(Style::Solid, "radiation-alt", '\u{f7ba}', "\u{f7ba}");
    /// `fa-solid fa-radio`.
    pub const RADIO: Icon = Icon::new(Style::Solid, "radio", '\u{f8d7}', "\u{f8d7}");
    /// `fa-solid fa-rainbow`.
    pub const RAINBOW: Icon = Icon::new(Style::Solid, "rainbow", '\u{f75b}', "\u{f75b}");
    /// `fa-solid fa-random`.
    pub const RANDOM: Icon = Icon::new(Style::Solid, "random", '\u{f074}', "\u{f074}");
    /// `fa-solid fa-ranking-star`.
    pub const RANKING_STAR: Icon = Icon::new(Style::Solid, "ranking-star", '\u{e561}', "\u{e561}");
    /// `fa-solid fa-receipt`.
    pub const RECEIPT: Icon = Icon::new(Style::Solid, "receipt", '\u{f543}', "\u{f543}");
    /// `fa-solid fa-record-vinyl`.
    pub const RECORD_VINYL: Icon = Icon::new(Style::Solid, "record-vinyl", '\u{f8d9}', "\u{f8d9}");
    /// `fa-solid fa-rectangle-ad`.
    pub const RECTANGLE_AD: Icon = Icon::new(Style::Solid, "rectangle-ad", '\u{f641}', "\u{f641}");
    /// `fa-solid fa-rectangle-list`.
    pub const RECTANGLE_LIST: Icon =
        Icon::new(Style::Solid, "rectangle-list", '\u{f022}', "\u{f022}");
    /// `fa-solid fa-rectangle-times`.
    pub const RECTANGLE_TIMES: Icon =
        Icon::new(Style::Solid, "rectangle-times", '\u{f410}', "\u{f410}");
    /// `fa-solid fa-rectangle-xmark`.
    pub const RECTANGLE_XMARK: Icon =
        Icon::new(Style::Solid, "rectangle-xmark", '\u{f410}', "\u{f410}");
    /// `fa-solid fa-recycle`.
    pub const RECYCLE: Icon = Icon::new(Style::Solid, "recycle", '\u{f1b8}', "\u{f1b8}");
    /// `fa-solid fa-redo`.
    pub const REDO: Icon = Icon::new(Style::Solid, "redo", '\u{f01e}', "\u{f01e}");
    /// `fa-solid fa-redo-alt`.
    pub const REDO_ALT: Icon = Icon::new(Style::Solid, "redo-alt", '\u{f2f9}', "\u{f2f9}");
    /// `fa-solid fa-refresh`.
    pub const REFRESH: Icon = Icon::new(Style::Solid, "refresh", '\u{f021}', "\u{f021}");
    /// `fa-solid fa-registered`.
    pub const REGISTERED: Icon = Icon::new(Style::Solid, "registered", '\u{f25d}', "\u{f25d}");
    /// `fa-solid fa-remove`.
    pub const REMOVE: Icon = Icon::new(Style::Solid, "remove", '\u{f00d}', "\u{f00d}");
    /// `fa-solid fa-remove-format`.
    pub const REMOVE_FORMAT: Icon =
        Icon::new(Style::Solid, "remove-format", '\u{f87d}', "\u{f87d}");
    /// `fa-solid fa-reorder`.
    pub const REORDER: Icon = Icon::new(Style::Solid, "reorder", '\u{f550}', "\u{f550}");
    /// `fa-solid fa-repeat`.
    pub const REPEAT: Icon = Icon::new(Style::Solid, "repeat", '\u{f363}', "\u{f363}");
    /// `fa-solid fa-reply`.
    pub const REPLY: Icon = Icon::new(Style::Solid, "reply", '\u{f3e5}', "\u{f3e5}");
    /// `fa-solid fa-reply-all`.
    pub const REPLY_ALL: Icon = Icon::new(Style::Solid, "reply-all", '\u{f122}', "\u{f122}");
    /// `fa-solid fa-republican`.
    pub const REPUBLICAN: Icon = Icon::new(Style::Solid, "republican", '\u{f75e}', "\u{f75e}");
    /// `fa-solid fa-restroom`.
    pub const RESTROOM: Icon = Icon::new(Style::Solid, "restroom", '\u{f7bd}', "\u{f7bd}");
    /// `fa-solid fa-retweet`.
    pub const RETWEET: Icon = Icon::new(Style::Solid, "retweet", '\u{f079}', "\u{f079}");
    /// `fa-solid fa-ribbon`.
    pub const RIBBON: Icon = Icon::new(Style::Solid, "ribbon", '\u{f4d6}', "\u{f4d6}");
    /// `fa-solid fa-right-from-bracket`.
    pub const RIGHT_FROM_BRACKET: Icon =
        Icon::new(Style::Solid, "right-from-bracket", '\u{f2f5}', "\u{f2f5}");
    /// `fa-solid fa-right-left`.
    pub const RIGHT_LEFT: Icon = Icon::new(Style::Solid, "right-left", '\u{f362}', "\u{f362}");
    /// `fa-solid fa-right-long`.
    pub const RIGHT_LONG: Icon = Icon::new(Style::Solid, "right-long", '\u{f30b}', "\u{f30b}");
    /// `fa-solid fa-right-to-bracket`.
    pub const RIGHT_TO_BRACKET: Icon =
        Icon::new(Style::Solid, "right-to-bracket", '\u{f2f6}', "\u{f2f6}");
    /// `fa-solid fa-ring`.
    pub const RING: Icon = Icon::new(Style::Solid, "ring", '\u{f70b}', "\u{f70b}");
    /// `fa-solid fa-rmb`.
    pub const RMB: Icon = Icon::new(Style::Solid, "rmb", '\u{f157}', "\u{f157}");
    /// `fa-solid fa-road`.
    pub const ROAD: Icon = Icon::new(Style::Solid, "road", '\u{f018}', "\u{f018}");
    /// `fa-solid fa-road-barrier`.
    pub const ROAD_BARRIER: Icon = Icon::new(Style::Solid, "road-barrier", '\u{e562}', "\u{e562}");
    /// `fa-solid fa-road-bridge`.
    pub const ROAD_BRIDGE: Icon = Icon::new(Style::Solid, "road-bridge", '\u{e563}', "\u{e563}");
    /// `fa-solid fa-road-circle-check`.
    pub const ROAD_CIRCLE_CHECK: Icon =
        Icon::new(Style::Solid, "road-circle-check", '\u{e564}', "\u{e564}");
    /// `fa-solid fa-road-circle-exclamation`.
    pub const ROAD_CIRCLE_EXCLAMATION: Icon = Icon::new(
        Style::Solid,
        "road-circle-exclamation",
        '\u{e565}',
        "\u{e565}",
    );
    /// `fa-solid fa-road-circle-xmark`.
    pub const ROAD_CIRCLE_XMARK: Icon =
        Icon::new(Style::Solid, "road-circle-xmark", '\u{e566}', "\u{e566}");
    /// `fa-solid fa-road-lock`.
    pub const ROAD_LOCK: Icon = Icon::new(Style::Solid, "road-lock", '\u{e567}', "\u{e567}");
    /// `fa-solid fa-road-spikes`.
    pub const ROAD_SPIKES: Icon = Icon::new(Style::Solid, "road-spikes", '\u{e568}', "\u{e568}");
    /// `fa-solid fa-robot`.
    pub const ROBOT: Icon = Icon::new(Style::Solid, "robot", '\u{f544}', "\u{f544}");
    /// `fa-solid fa-rocket`.
    pub const ROCKET: Icon = Icon::new(Style::Solid, "rocket", '\u{f135}', "\u{f135}");
    /// `fa-solid fa-rod-asclepius`.
    pub const ROD_ASCLEPIUS: Icon =
        Icon::new(Style::Solid, "rod-asclepius", '\u{e579}', "\u{e579}");
    /// `fa-solid fa-rod-snake`.
    pub const ROD_SNAKE: Icon = Icon::new(Style::Solid, "rod-snake", '\u{e579}', "\u{e579}");
    /// `fa-solid fa-rotate`.
    pub const ROTATE: Icon = Icon::new(Style::Solid, "rotate", '\u{f2f1}', "\u{f2f1}");
    /// `fa-solid fa-rotate-back`.
    pub const ROTATE_BACK: Icon = Icon::new(Style::Solid, "rotate-back", '\u{f2ea}', "\u{f2ea}");
    /// `fa-solid fa-rotate-backward`.
    pub const ROTATE_BACKWARD: Icon =
        Icon::new(Style::Solid, "rotate-backward", '\u{f2ea}', "\u{f2ea}");
    /// `fa-solid fa-rotate-forward`.
    pub const ROTATE_FORWARD: Icon =
        Icon::new(Style::Solid, "rotate-forward", '\u{f2f9}', "\u{f2f9}");
    /// `fa-solid fa-rotate-left`.
    pub const ROTATE_LEFT: Icon = Icon::new(Style::Solid, "rotate-left", '\u{f2ea}', "\u{f2ea}");
    /// `fa-solid fa-rotate-right`.
    pub const ROTATE_RIGHT: Icon = Icon::new(Style::Solid, "rotate-right", '\u{f2f9}', "\u{f2f9}");
    /// `fa-solid fa-rouble`.
    pub const ROUBLE: Icon = Icon::new(Style::Solid, "rouble", '\u{f158}', "\u{f158}");
    /// `fa-solid fa-route`.
    pub const ROUTE: Icon = Icon::new(Style::Solid, "route", '\u{f4d7}', "\u{f4d7}");
    /// `fa-solid fa-rss`.
    pub const RSS: Icon = Icon::new(Style::Solid, "rss", '\u{f09e}', "\u{f09e}");
    /// `fa-solid fa-rss-square`.
    pub const RSS_SQUARE: Icon = Icon::new(Style::Solid, "rss-square", '\u{f143}', "\u{f143}");
    /// `fa-solid fa-rub`.
    pub const RUB: Icon = Icon::new(Style::Solid, "rub", '\u{f158}', "\u{f158}");
    /// `fa-solid fa-ruble`.
    pub const RUBLE: Icon = Icon::new(Style::Solid, "ruble", '\u{f158}', "\u{f158}");
    /// `fa-solid fa-ruble-sign`.
    pub const RUBLE_SIGN: Icon = Icon::new(Style::Solid, "ruble-sign", '\u{f158}', "\u{f158}");
    /// `fa-solid fa-rug`.
    pub const RUG: Icon = Icon::new(Style::Solid, "rug", '\u{e569}', "\u{e569}");
    /// `fa-solid fa-ruler`.
    pub const RULER: Icon = Icon::new(Style::Solid, "ruler", '\u{f545}', "\u{f545}");
    /// `fa-solid fa-ruler-combined`.
    pub const RULER_COMBINED: Icon =
        Icon::new(Style::Solid, "ruler-combined", '\u{f546}', "\u{f546}");
    /// `fa-solid fa-ruler-horizontal`.
    pub const RULER_HORIZONTAL: Icon =
        Icon::new(Style::Solid, "ruler-horizontal", '\u{f547}', "\u{f547}");
    /// `fa-solid fa-ruler-vertical`.
    pub const RULER_VERTICAL: Icon =
        Icon::new(Style::Solid, "ruler-vertical", '\u{f548}', "\u{f548}");
    /// `fa-solid fa-running`.
    pub const RUNNING: Icon = Icon::new(Style::Solid, "running", '\u{f70c}', "\u{f70c}");
    /// `fa-solid fa-rupee`.
    pub const RUPEE: Icon = Icon::new(Style::Solid, "rupee", '\u{f156}', "\u{f156}");
    /// `fa-solid fa-rupee-sign`.
    pub const RUPEE_SIGN: Icon = Icon::new(Style::Solid, "rupee-sign", '\u{f156}', "\u{f156}");
    /// `fa-solid fa-rupiah-sign`.
    pub const RUPIAH_SIGN: Icon = Icon::new(Style::Solid, "rupiah-sign", '\u{e23d}', "\u{e23d}");
    /// `fa-solid fa-s`.
    pub const S: Icon = Icon::new(Style::Solid, "s", '\u{53}', "\u{53}");
    /// `fa-solid fa-sack-dollar`.
    pub const SACK_DOLLAR: Icon = Icon::new(Style::Solid, "sack-dollar", '\u{f81d}', "\u{f81d}");
    /// `fa-solid fa-sack-xmark`.
    pub const SACK_XMARK: Icon = Icon::new(Style::Solid, "sack-xmark", '\u{e56a}', "\u{e56a}");
    /// `fa-solid fa-sad-cry`.
    pub const SAD_CRY: Icon = Icon::new(Style::Solid, "sad-cry", '\u{f5b3}', "\u{f5b3}");
    /// `fa-solid fa-sad-tear`.
    pub const SAD_TEAR: Icon = Icon::new(Style::Solid, "sad-tear", '\u{f5b4}', "\u{f5b4}");
    /// `fa-solid fa-sagittarius`.
    pub const SAGITTARIUS: Icon = Icon::new(Style::Solid, "sagittarius", '\u{e84d}', "\u{e84d}");
    /// `fa-solid fa-sailboat`.
    pub const SAILBOAT: Icon = Icon::new(Style::Solid, "sailboat", '\u{e445}', "\u{e445}");
    /// `fa-solid fa-satellite`.
    pub const SATELLITE: Icon = Icon::new(Style::Solid, "satellite", '\u{f7bf}', "\u{f7bf}");
    /// `fa-solid fa-satellite-dish`.
    pub const SATELLITE_DISH: Icon =
        Icon::new(Style::Solid, "satellite-dish", '\u{f7c0}', "\u{f7c0}");
    /// `fa-solid fa-save`.
    pub const SAVE: Icon = Icon::new(Style::Solid, "save", '\u{f0c7}', "\u{f0c7}");
    /// `fa-solid fa-scale-balanced`.
    pub const SCALE_BALANCED: Icon =
        Icon::new(Style::Solid, "scale-balanced", '\u{f24e}', "\u{f24e}");
    /// `fa-solid fa-scale-unbalanced`.
    pub const SCALE_UNBALANCED: Icon =
        Icon::new(Style::Solid, "scale-unbalanced", '\u{f515}', "\u{f515}");
    /// `fa-solid fa-scale-unbalanced-flip`.
    pub const SCALE_UNBALANCED_FLIP: Icon = Icon::new(
        Style::Solid,
        "scale-unbalanced-flip",
        '\u{f516}',
        "\u{f516}",
    );
    /// `fa-solid fa-school`.
    pub const SCHOOL: Icon = Icon::new(Style::Solid, "school", '\u{f549}', "\u{f549}");
    /// `fa-solid fa-school-circle-check`.
    pub const SCHOOL_CIRCLE_CHECK: Icon =
        Icon::new(Style::Solid, "school-circle-check", '\u{e56b}', "\u{e56b}");
    /// `fa-solid fa-school-circle-exclamation`.
    pub const SCHOOL_CIRCLE_EXCLAMATION: Icon = Icon::new(
        Style::Solid,
        "school-circle-exclamation",
        '\u{e56c}',
        "\u{e56c}",
    );
    /// `fa-solid fa-school-circle-xmark`.
    pub const SCHOOL_CIRCLE_XMARK: Icon =
        Icon::new(Style::Solid, "school-circle-xmark", '\u{e56d}', "\u{e56d}");
    /// `fa-solid fa-school-flag`.
    pub const SCHOOL_FLAG: Icon = Icon::new(Style::Solid, "school-flag", '\u{e56e}', "\u{e56e}");
    /// `fa-solid fa-school-lock`.
    pub const SCHOOL_LOCK: Icon = Icon::new(Style::Solid, "school-lock", '\u{e56f}', "\u{e56f}");
    /// `fa-solid fa-scissors`.
    pub const SCISSORS: Icon = Icon::new(Style::Solid, "scissors", '\u{f0c4}', "\u{f0c4}");
    /// `fa-solid fa-scorpio`.
    pub const SCORPIO: Icon = Icon::new(Style::Solid, "scorpio", '\u{e84e}', "\u{e84e}");
    /// `fa-solid fa-screwdriver`.
    pub const SCREWDRIVER: Icon = Icon::new(Style::Solid, "screwdriver", '\u{f54a}', "\u{f54a}");
    /// `fa-solid fa-screwdriver-wrench`.
    pub const SCREWDRIVER_WRENCH: Icon =
        Icon::new(Style::Solid, "screwdriver-wrench", '\u{f7d9}', "\u{f7d9}");
    /// `fa-solid fa-scroll`.
    pub const SCROLL: Icon = Icon::new(Style::Solid, "scroll", '\u{f70e}', "\u{f70e}");
    /// `fa-solid fa-scroll-torah`.
    pub const SCROLL_TORAH: Icon = Icon::new(Style::Solid, "scroll-torah", '\u{f6a0}', "\u{f6a0}");
    /// `fa-solid fa-sd-card`.
    pub const SD_CARD: Icon = Icon::new(Style::Solid, "sd-card", '\u{f7c2}', "\u{f7c2}");
    /// `fa-solid fa-search`.
    pub const SEARCH: Icon = Icon::new(Style::Solid, "search", '\u{f002}', "\u{f002}");
    /// `fa-solid fa-search-dollar`.
    pub const SEARCH_DOLLAR: Icon =
        Icon::new(Style::Solid, "search-dollar", '\u{f688}', "\u{f688}");
    /// `fa-solid fa-search-location`.
    pub const SEARCH_LOCATION: Icon =
        Icon::new(Style::Solid, "search-location", '\u{f689}', "\u{f689}");
    /// `fa-solid fa-search-minus`.
    pub const SEARCH_MINUS: Icon = Icon::new(Style::Solid, "search-minus", '\u{f010}', "\u{f010}");
    /// `fa-solid fa-search-plus`.
    pub const SEARCH_PLUS: Icon = Icon::new(Style::Solid, "search-plus", '\u{f00e}', "\u{f00e}");
    /// `fa-solid fa-section`.
    pub const SECTION: Icon = Icon::new(Style::Solid, "section", '\u{e447}', "\u{e447}");
    /// `fa-solid fa-seedling`.
    pub const SEEDLING: Icon = Icon::new(Style::Solid, "seedling", '\u{f4d8}', "\u{f4d8}");
    /// `fa-solid fa-septagon`.
    pub const SEPTAGON: Icon = Icon::new(Style::Solid, "septagon", '\u{e820}', "\u{e820}");
    /// `fa-solid fa-server`.
    pub const SERVER: Icon = Icon::new(Style::Solid, "server", '\u{f233}', "\u{f233}");
    /// `fa-solid fa-shapes`.
    pub const SHAPES: Icon = Icon::new(Style::Solid, "shapes", '\u{f61f}', "\u{f61f}");
    /// `fa-solid fa-share`.
    pub const SHARE: Icon = Icon::new(Style::Solid, "share", '\u{f064}', "\u{f064}");
    /// `fa-solid fa-share-alt`.
    pub const SHARE_ALT: Icon = Icon::new(Style::Solid, "share-alt", '\u{f1e0}', "\u{f1e0}");
    /// `fa-solid fa-share-alt-square`.
    pub const SHARE_ALT_SQUARE: Icon =
        Icon::new(Style::Solid, "share-alt-square", '\u{f1e1}', "\u{f1e1}");
    /// `fa-solid fa-share-from-square`.
    pub const SHARE_FROM_SQUARE: Icon =
        Icon::new(Style::Solid, "share-from-square", '\u{f14d}', "\u{f14d}");
    /// `fa-solid fa-share-nodes`.
    pub const SHARE_NODES: Icon = Icon::new(Style::Solid, "share-nodes", '\u{f1e0}', "\u{f1e0}");
    /// `fa-solid fa-share-square`.
    pub const SHARE_SQUARE: Icon = Icon::new(Style::Solid, "share-square", '\u{f14d}', "\u{f14d}");
    /// `fa-solid fa-sheet-plastic`.
    pub const SHEET_PLASTIC: Icon =
        Icon::new(Style::Solid, "sheet-plastic", '\u{e571}', "\u{e571}");
    /// `fa-solid fa-shekel`.
    pub const SHEKEL: Icon = Icon::new(Style::Solid, "shekel", '\u{f20b}', "\u{f20b}");
    /// `fa-solid fa-shekel-sign`.
    pub const SHEKEL_SIGN: Icon = Icon::new(Style::Solid, "shekel-sign", '\u{f20b}', "\u{f20b}");
    /// `fa-solid fa-sheqel`.
    pub const SHEQEL: Icon = Icon::new(Style::Solid, "sheqel", '\u{f20b}', "\u{f20b}");
    /// `fa-solid fa-sheqel-sign`.
    pub const SHEQEL_SIGN: Icon = Icon::new(Style::Solid, "sheqel-sign", '\u{f20b}', "\u{f20b}");
    /// `fa-solid fa-shield`.
    pub const SHIELD: Icon = Icon::new(Style::Solid, "shield", '\u{f132}', "\u{f132}");
    /// `fa-solid fa-shield-alt`.
    pub const SHIELD_ALT: Icon = Icon::new(Style::Solid, "shield-alt", '\u{f3ed}', "\u{f3ed}");
    /// `fa-solid fa-shield-blank`.
    pub const SHIELD_BLANK: Icon = Icon::new(Style::Solid, "shield-blank", '\u{f132}', "\u{f132}");
    /// `fa-solid fa-shield-cat`.
    pub const SHIELD_CAT: Icon = Icon::new(Style::Solid, "shield-cat", '\u{e572}', "\u{e572}");
    /// `fa-solid fa-shield-dog`.
    pub const SHIELD_DOG: Icon = Icon::new(Style::Solid, "shield-dog", '\u{e573}', "\u{e573}");
    /// `fa-solid fa-shield-halved`.
    pub const SHIELD_HALVED: Icon =
        Icon::new(Style::Solid, "shield-halved", '\u{f3ed}', "\u{f3ed}");
    /// `fa-solid fa-shield-heart`.
    pub const SHIELD_HEART: Icon = Icon::new(Style::Solid, "shield-heart", '\u{e574}', "\u{e574}");
    /// `fa-solid fa-shield-virus`.
    pub const SHIELD_VIRUS: Icon = Icon::new(Style::Solid, "shield-virus", '\u{e06c}', "\u{e06c}");
    /// `fa-solid fa-ship`.
    pub const SHIP: Icon = Icon::new(Style::Solid, "ship", '\u{f21a}', "\u{f21a}");
    /// `fa-solid fa-shipping-fast`.
    pub const SHIPPING_FAST: Icon =
        Icon::new(Style::Solid, "shipping-fast", '\u{f48b}', "\u{f48b}");
    /// `fa-solid fa-shirt`.
    pub const SHIRT: Icon = Icon::new(Style::Solid, "shirt", '\u{f553}', "\u{f553}");
    /// `fa-solid fa-shoe-prints`.
    pub const SHOE_PRINTS: Icon = Icon::new(Style::Solid, "shoe-prints", '\u{f54b}', "\u{f54b}");
    /// `fa-solid fa-shop`.
    pub const SHOP: Icon = Icon::new(Style::Solid, "shop", '\u{f54f}', "\u{f54f}");
    /// `fa-solid fa-shop-lock`.
    pub const SHOP_LOCK: Icon = Icon::new(Style::Solid, "shop-lock", '\u{e4a5}', "\u{e4a5}");
    /// `fa-solid fa-shop-slash`.
    pub const SHOP_SLASH: Icon = Icon::new(Style::Solid, "shop-slash", '\u{e070}', "\u{e070}");
    /// `fa-solid fa-shopping-bag`.
    pub const SHOPPING_BAG: Icon = Icon::new(Style::Solid, "shopping-bag", '\u{f290}', "\u{f290}");
    /// `fa-solid fa-shopping-basket`.
    pub const SHOPPING_BASKET: Icon =
        Icon::new(Style::Solid, "shopping-basket", '\u{f291}', "\u{f291}");
    /// `fa-solid fa-shopping-cart`.
    pub const SHOPPING_CART: Icon =
        Icon::new(Style::Solid, "shopping-cart", '\u{f07a}', "\u{f07a}");
    /// `fa-solid fa-shower`.
    pub const SHOWER: Icon = Icon::new(Style::Solid, "shower", '\u{f2cc}', "\u{f2cc}");
    /// `fa-solid fa-shrimp`.
    pub const SHRIMP: Icon = Icon::new(Style::Solid, "shrimp", '\u{e448}', "\u{e448}");
    /// `fa-solid fa-shuffle`.
    pub const SHUFFLE: Icon = Icon::new(Style::Solid, "shuffle", '\u{f074}', "\u{f074}");
    /// `fa-solid fa-shuttle-space`.
    pub const SHUTTLE_SPACE: Icon =
        Icon::new(Style::Solid, "shuttle-space", '\u{f197}', "\u{f197}");
    /// `fa-solid fa-shuttle-van`.
    pub const SHUTTLE_VAN: Icon = Icon::new(Style::Solid, "shuttle-van", '\u{f5b6}', "\u{f5b6}");
    /// `fa-solid fa-sign`.
    pub const SIGN: Icon = Icon::new(Style::Solid, "sign", '\u{f4d9}', "\u{f4d9}");
    /// `fa-solid fa-sign-hanging`.
    pub const SIGN_HANGING: Icon = Icon::new(Style::Solid, "sign-hanging", '\u{f4d9}', "\u{f4d9}");
    /// `fa-solid fa-sign-in`.
    pub const SIGN_IN: Icon = Icon::new(Style::Solid, "sign-in", '\u{f090}', "\u{f090}");
    /// `fa-solid fa-sign-in-alt`.
    pub const SIGN_IN_ALT: Icon = Icon::new(Style::Solid, "sign-in-alt", '\u{f2f6}', "\u{f2f6}");
    /// `fa-solid fa-sign-language`.
    pub const SIGN_LANGUAGE: Icon =
        Icon::new(Style::Solid, "sign-language", '\u{f2a7}', "\u{f2a7}");
    /// `fa-solid fa-sign-out`.
    pub const SIGN_OUT: Icon = Icon::new(Style::Solid, "sign-out", '\u{f08b}', "\u{f08b}");
    /// `fa-solid fa-sign-out-alt`.
    pub const SIGN_OUT_ALT: Icon = Icon::new(Style::Solid, "sign-out-alt", '\u{f2f5}', "\u{f2f5}");
    /// `fa-solid fa-signal`.
    pub const SIGNAL: Icon = Icon::new(Style::Solid, "signal", '\u{f012}', "\u{f012}");
    /// `fa-solid fa-signal-5`.
    pub const SIGNAL_5: Icon = Icon::new(Style::Solid, "signal-5", '\u{f012}', "\u{f012}");
    /// `fa-solid fa-signal-perfect`.
    pub const SIGNAL_PERFECT: Icon =
        Icon::new(Style::Solid, "signal-perfect", '\u{f012}', "\u{f012}");
    /// `fa-solid fa-signature`.
    pub const SIGNATURE: Icon = Icon::new(Style::Solid, "signature", '\u{f5b7}', "\u{f5b7}");
    /// `fa-solid fa-signing`.
    pub const SIGNING: Icon = Icon::new(Style::Solid, "signing", '\u{f2a7}', "\u{f2a7}");
    /// `fa-solid fa-signs-post`.
    pub const SIGNS_POST: Icon = Icon::new(Style::Solid, "signs-post", '\u{f277}', "\u{f277}");
    /// `fa-solid fa-sim-card`.
    pub const SIM_CARD: Icon = Icon::new(Style::Solid, "sim-card", '\u{f7c4}', "\u{f7c4}");
    /// `fa-solid fa-single-quote-left`.
    pub const SINGLE_QUOTE_LEFT: Icon =
        Icon::new(Style::Solid, "single-quote-left", '\u{e81b}', "\u{e81b}");
    /// `fa-solid fa-single-quote-right`.
    pub const SINGLE_QUOTE_RIGHT: Icon =
        Icon::new(Style::Solid, "single-quote-right", '\u{e81c}', "\u{e81c}");
    /// `fa-solid fa-sink`.
    pub const SINK: Icon = Icon::new(Style::Solid, "sink", '\u{e06d}', "\u{e06d}");
    /// `fa-solid fa-sitemap`.
    pub const SITEMAP: Icon = Icon::new(Style::Solid, "sitemap", '\u{f0e8}', "\u{f0e8}");
    /// `fa-solid fa-skating`.
    pub const SKATING: Icon = Icon::new(Style::Solid, "skating", '\u{f7c5}', "\u{f7c5}");
    /// `fa-solid fa-skiing`.
    pub const SKIING: Icon = Icon::new(Style::Solid, "skiing", '\u{f7c9}', "\u{f7c9}");
    /// `fa-solid fa-skiing-nordic`.
    pub const SKIING_NORDIC: Icon =
        Icon::new(Style::Solid, "skiing-nordic", '\u{f7ca}', "\u{f7ca}");
    /// `fa-solid fa-skull`.
    pub const SKULL: Icon = Icon::new(Style::Solid, "skull", '\u{f54c}', "\u{f54c}");
    /// `fa-solid fa-skull-crossbones`.
    pub const SKULL_CROSSBONES: Icon =
        Icon::new(Style::Solid, "skull-crossbones", '\u{f714}', "\u{f714}");
    /// `fa-solid fa-slash`.
    pub const SLASH: Icon = Icon::new(Style::Solid, "slash", '\u{f715}', "\u{f715}");
    /// `fa-solid fa-sleigh`.
    pub const SLEIGH: Icon = Icon::new(Style::Solid, "sleigh", '\u{f7cc}', "\u{f7cc}");
    /// `fa-solid fa-sliders`.
    pub const SLIDERS: Icon = Icon::new(Style::Solid, "sliders", '\u{f1de}', "\u{f1de}");
    /// `fa-solid fa-sliders-h`.
    pub const SLIDERS_H: Icon = Icon::new(Style::Solid, "sliders-h", '\u{f1de}', "\u{f1de}");
    /// `fa-solid fa-smile`.
    pub const SMILE: Icon = Icon::new(Style::Solid, "smile", '\u{f118}', "\u{f118}");
    /// `fa-solid fa-smile-beam`.
    pub const SMILE_BEAM: Icon = Icon::new(Style::Solid, "smile-beam", '\u{f5b8}', "\u{f5b8}");
    /// `fa-solid fa-smile-wink`.
    pub const SMILE_WINK: Icon = Icon::new(Style::Solid, "smile-wink", '\u{f4da}', "\u{f4da}");
    /// `fa-solid fa-smog`.
    pub const SMOG: Icon = Icon::new(Style::Solid, "smog", '\u{f75f}', "\u{f75f}");
    /// `fa-solid fa-smoking`.
    pub const SMOKING: Icon = Icon::new(Style::Solid, "smoking", '\u{f48d}', "\u{f48d}");
    /// `fa-solid fa-smoking-ban`.
    pub const SMOKING_BAN: Icon = Icon::new(Style::Solid, "smoking-ban", '\u{f54d}', "\u{f54d}");
    /// `fa-solid fa-sms`.
    pub const SMS: Icon = Icon::new(Style::Solid, "sms", '\u{f7cd}', "\u{f7cd}");
    /// `fa-solid fa-snowboarding`.
    pub const SNOWBOARDING: Icon = Icon::new(Style::Solid, "snowboarding", '\u{f7ce}', "\u{f7ce}");
    /// `fa-solid fa-snowflake`.
    pub const SNOWFLAKE: Icon = Icon::new(Style::Solid, "snowflake", '\u{f2dc}', "\u{f2dc}");
    /// `fa-solid fa-snowman`.
    pub const SNOWMAN: Icon = Icon::new(Style::Solid, "snowman", '\u{f7d0}', "\u{f7d0}");
    /// `fa-solid fa-snowplow`.
    pub const SNOWPLOW: Icon = Icon::new(Style::Solid, "snowplow", '\u{f7d2}', "\u{f7d2}");
    /// `fa-solid fa-soap`.
    pub const SOAP: Icon = Icon::new(Style::Solid, "soap", '\u{e06e}', "\u{e06e}");
    /// `fa-solid fa-soccer-ball`.
    pub const SOCCER_BALL: Icon = Icon::new(Style::Solid, "soccer-ball", '\u{f1e3}', "\u{f1e3}");
    /// `fa-solid fa-socks`.
    pub const SOCKS: Icon = Icon::new(Style::Solid, "socks", '\u{f696}', "\u{f696}");
    /// `fa-solid fa-solar-panel`.
    pub const SOLAR_PANEL: Icon = Icon::new(Style::Solid, "solar-panel", '\u{f5ba}', "\u{f5ba}");
    /// `fa-solid fa-sort`.
    pub const SORT: Icon = Icon::new(Style::Solid, "sort", '\u{f0dc}', "\u{f0dc}");
    /// `fa-solid fa-sort-alpha-asc`.
    pub const SORT_ALPHA_ASC: Icon =
        Icon::new(Style::Solid, "sort-alpha-asc", '\u{f15d}', "\u{f15d}");
    /// `fa-solid fa-sort-alpha-desc`.
    pub const SORT_ALPHA_DESC: Icon =
        Icon::new(Style::Solid, "sort-alpha-desc", '\u{f881}', "\u{f881}");
    /// `fa-solid fa-sort-alpha-down`.
    pub const SORT_ALPHA_DOWN: Icon =
        Icon::new(Style::Solid, "sort-alpha-down", '\u{f15d}', "\u{f15d}");
    /// `fa-solid fa-sort-alpha-down-alt`.
    pub const SORT_ALPHA_DOWN_ALT: Icon =
        Icon::new(Style::Solid, "sort-alpha-down-alt", '\u{f881}', "\u{f881}");
    /// `fa-solid fa-sort-alpha-up`.
    pub const SORT_ALPHA_UP: Icon =
        Icon::new(Style::Solid, "sort-alpha-up", '\u{f15e}', "\u{f15e}");
    /// `fa-solid fa-sort-alpha-up-alt`.
    pub const SORT_ALPHA_UP_ALT: Icon =
        Icon::new(Style::Solid, "sort-alpha-up-alt", '\u{f882}', "\u{f882}");
    /// `fa-solid fa-sort-amount-asc`.
    pub const SORT_AMOUNT_ASC: Icon =
        Icon::new(Style::Solid, "sort-amount-asc", '\u{f160}', "\u{f160}");
    /// `fa-solid fa-sort-amount-desc`.
    pub const SORT_AMOUNT_DESC: Icon =
        Icon::new(Style::Solid, "sort-amount-desc", '\u{f884}', "\u{f884}");
    /// `fa-solid fa-sort-amount-down`.
    pub const SORT_AMOUNT_DOWN: Icon =
        Icon::new(Style::Solid, "sort-amount-down", '\u{f160}', "\u{f160}");
    /// `fa-solid fa-sort-amount-down-alt`.
    pub const SORT_AMOUNT_DOWN_ALT: Icon =
        Icon::new(Style::Solid, "sort-amount-down-alt", '\u{f884}', "\u{f884}");
    /// `fa-solid fa-sort-amount-up`.
    pub const SORT_AMOUNT_UP: Icon =
        Icon::new(Style::Solid, "sort-amount-up", '\u{f161}', "\u{f161}");
    /// `fa-solid fa-sort-amount-up-alt`.
    pub const SORT_AMOUNT_UP_ALT: Icon =
        Icon::new(Style::Solid, "sort-amount-up-alt", '\u{f885}', "\u{f885}");
    /// `fa-solid fa-sort-asc`.
    pub const SORT_ASC: Icon = Icon::new(Style::Solid, "sort-asc", '\u{f0de}', "\u{f0de}");
    /// `fa-solid fa-sort-desc`.
    pub const SORT_DESC: Icon = Icon::new(Style::Solid, "sort-desc", '\u{f0dd}', "\u{f0dd}");
    /// `fa-solid fa-sort-down`.
    pub const SORT_DOWN: Icon = Icon::new(Style::Solid, "sort-down", '\u{f0dd}', "\u{f0dd}");
    /// `fa-solid fa-sort-numeric-asc`.
    pub const SORT_NUMERIC_ASC: Icon =
        Icon::new(Style::Solid, "sort-numeric-asc", '\u{f162}', "\u{f162}");
    /// `fa-solid fa-sort-numeric-desc`.
    pub const SORT_NUMERIC_DESC: Icon =
        Icon::new(Style::Solid, "sort-numeric-desc", '\u{f886}', "\u{f886}");
    /// `fa-solid fa-sort-numeric-down`.
    pub const SORT_NUMERIC_DOWN: Icon =
        Icon::new(Style::Solid, "sort-numeric-down", '\u{f162}', "\u{f162}");
    /// `fa-solid fa-sort-numeric-down-alt`.
    pub const SORT_NUMERIC_DOWN_ALT: Icon = Icon::new(
        Style::Solid,
        "sort-numeric-down-alt",
        '\u{f886}',
        "\u{f886}",
    );
    /// `fa-solid fa-sort-numeric-up`.
    pub const SORT_NUMERIC_UP: Icon =
        Icon::new(Style::Solid, "sort-numeric-up", '\u{f163}', "\u{f163}");
    /// `fa-solid fa-sort-numeric-up-alt`.
    pub const SORT_NUMERIC_UP_ALT: Icon =
        Icon::new(Style::Solid, "sort-numeric-up-alt", '\u{f887}', "\u{f887}");
    /// `fa-solid fa-sort-up`.
    pub const SORT_UP: Icon = Icon::new(Style::Solid, "sort-up", '\u{f0de}', "\u{f0de}");
    /// `fa-solid fa-spa`.
    pub const SPA: Icon = Icon::new(Style::Solid, "spa", '\u{f5bb}', "\u{f5bb}");
    /// `fa-solid fa-space-shuttle`.
    pub const SPACE_SHUTTLE: Icon =
        Icon::new(Style::Solid, "space-shuttle", '\u{f197}', "\u{f197}");
    /// `fa-solid fa-spaghetti-monster-flying`.
    pub const SPAGHETTI_MONSTER_FLYING: Icon = Icon::new(
        Style::Solid,
        "spaghetti-monster-flying",
        '\u{f67b}',
        "\u{f67b}",
    );
    /// `fa-solid fa-spell-check`.
    pub const SPELL_CHECK: Icon = Icon::new(Style::Solid, "spell-check", '\u{f891}', "\u{f891}");
    /// `fa-solid fa-spider`.
    pub const SPIDER: Icon = Icon::new(Style::Solid, "spider", '\u{f717}', "\u{f717}");
    /// `fa-solid fa-spinner`.
    pub const SPINNER: Icon = Icon::new(Style::Solid, "spinner", '\u{f110}', "\u{f110}");
    /// `fa-solid fa-spiral`.
    pub const SPIRAL: Icon = Icon::new(Style::Solid, "spiral", '\u{e80a}', "\u{e80a}");
    /// `fa-solid fa-splotch`.
    pub const SPLOTCH: Icon = Icon::new(Style::Solid, "splotch", '\u{f5bc}', "\u{f5bc}");
    /// `fa-solid fa-spoon`.
    pub const SPOON: Icon = Icon::new(Style::Solid, "spoon", '\u{f2e5}', "\u{f2e5}");
    /// `fa-solid fa-spray-can`.
    pub const SPRAY_CAN: Icon = Icon::new(Style::Solid, "spray-can", '\u{f5bd}', "\u{f5bd}");
    /// `fa-solid fa-spray-can-sparkles`.
    pub const SPRAY_CAN_SPARKLES: Icon =
        Icon::new(Style::Solid, "spray-can-sparkles", '\u{f5d0}', "\u{f5d0}");
    /// `fa-solid fa-sprout`.
    pub const SPROUT: Icon = Icon::new(Style::Solid, "sprout", '\u{f4d8}', "\u{f4d8}");
    /// `fa-solid fa-square`.
    pub const SQUARE: Icon = Icon::new(Style::Solid, "square", '\u{f0c8}', "\u{f0c8}");
    /// `fa-solid fa-square-arrow-up-right`.
    pub const SQUARE_ARROW_UP_RIGHT: Icon = Icon::new(
        Style::Solid,
        "square-arrow-up-right",
        '\u{f14c}',
        "\u{f14c}",
    );
    /// `fa-solid fa-square-binary`.
    pub const SQUARE_BINARY: Icon =
        Icon::new(Style::Solid, "square-binary", '\u{e69b}', "\u{e69b}");
    /// `fa-solid fa-square-caret-down`.
    pub const SQUARE_CARET_DOWN: Icon =
        Icon::new(Style::Solid, "square-caret-down", '\u{f150}', "\u{f150}");
    /// `fa-solid fa-square-caret-left`.
    pub const SQUARE_CARET_LEFT: Icon =
        Icon::new(Style::Solid, "square-caret-left", '\u{f191}', "\u{f191}");
    /// `fa-solid fa-square-caret-right`.
    pub const SQUARE_CARET_RIGHT: Icon =
        Icon::new(Style::Solid, "square-caret-right", '\u{f152}', "\u{f152}");
    /// `fa-solid fa-square-caret-up`.
    pub const SQUARE_CARET_UP: Icon =
        Icon::new(Style::Solid, "square-caret-up", '\u{f151}', "\u{f151}");
    /// `fa-solid fa-square-check`.
    pub const SQUARE_CHECK: Icon = Icon::new(Style::Solid, "square-check", '\u{f14a}', "\u{f14a}");
    /// `fa-solid fa-square-envelope`.
    pub const SQUARE_ENVELOPE: Icon =
        Icon::new(Style::Solid, "square-envelope", '\u{f199}', "\u{f199}");
    /// `fa-solid fa-square-full`.
    pub const SQUARE_FULL: Icon = Icon::new(Style::Solid, "square-full", '\u{f45c}', "\u{f45c}");
    /// `fa-solid fa-square-h`.
    pub const SQUARE_H: Icon = Icon::new(Style::Solid, "square-h", '\u{f0fd}', "\u{f0fd}");
    /// `fa-solid fa-square-minus`.
    pub const SQUARE_MINUS: Icon = Icon::new(Style::Solid, "square-minus", '\u{f146}', "\u{f146}");
    /// `fa-solid fa-square-nfi`.
    pub const SQUARE_NFI: Icon = Icon::new(Style::Solid, "square-nfi", '\u{e576}', "\u{e576}");
    /// `fa-solid fa-square-parking`.
    pub const SQUARE_PARKING: Icon =
        Icon::new(Style::Solid, "square-parking", '\u{f540}', "\u{f540}");
    /// `fa-solid fa-square-pen`.
    pub const SQUARE_PEN: Icon = Icon::new(Style::Solid, "square-pen", '\u{f14b}', "\u{f14b}");
    /// `fa-solid fa-square-person-confined`.
    pub const SQUARE_PERSON_CONFINED: Icon = Icon::new(
        Style::Solid,
        "square-person-confined",
        '\u{e577}',
        "\u{e577}",
    );
    /// `fa-solid fa-square-phone`.
    pub const SQUARE_PHONE: Icon = Icon::new(Style::Solid, "square-phone", '\u{f098}', "\u{f098}");
    /// `fa-solid fa-square-phone-flip`.
    pub const SQUARE_PHONE_FLIP: Icon =
        Icon::new(Style::Solid, "square-phone-flip", '\u{f87b}', "\u{f87b}");
    /// `fa-solid fa-square-plus`.
    pub const SQUARE_PLUS: Icon = Icon::new(Style::Solid, "square-plus", '\u{f0fe}', "\u{f0fe}");
    /// `fa-solid fa-square-poll-horizontal`.
    pub const SQUARE_POLL_HORIZONTAL: Icon = Icon::new(
        Style::Solid,
        "square-poll-horizontal",
        '\u{f682}',
        "\u{f682}",
    );
    /// `fa-solid fa-square-poll-vertical`.
    pub const SQUARE_POLL_VERTICAL: Icon =
        Icon::new(Style::Solid, "square-poll-vertical", '\u{f681}', "\u{f681}");
    /// `fa-solid fa-square-root-alt`.
    pub const SQUARE_ROOT_ALT: Icon =
        Icon::new(Style::Solid, "square-root-alt", '\u{f698}', "\u{f698}");
    /// `fa-solid fa-square-root-variable`.
    pub const SQUARE_ROOT_VARIABLE: Icon =
        Icon::new(Style::Solid, "square-root-variable", '\u{f698}', "\u{f698}");
    /// `fa-solid fa-square-rss`.
    pub const SQUARE_RSS: Icon = Icon::new(Style::Solid, "square-rss", '\u{f143}', "\u{f143}");
    /// `fa-solid fa-square-share-nodes`.
    pub const SQUARE_SHARE_NODES: Icon =
        Icon::new(Style::Solid, "square-share-nodes", '\u{f1e1}', "\u{f1e1}");
    /// `fa-solid fa-square-up-right`.
    pub const SQUARE_UP_RIGHT: Icon =
        Icon::new(Style::Solid, "square-up-right", '\u{f360}', "\u{f360}");
    /// `fa-solid fa-square-virus`.
    pub const SQUARE_VIRUS: Icon = Icon::new(Style::Solid, "square-virus", '\u{e578}', "\u{e578}");
    /// `fa-solid fa-square-xmark`.
    pub const SQUARE_XMARK: Icon = Icon::new(Style::Solid, "square-xmark", '\u{f2d3}', "\u{f2d3}");
    /// `fa-solid fa-staff-aesculapius`.
    pub const STAFF_AESCULAPIUS: Icon =
        Icon::new(Style::Solid, "staff-aesculapius", '\u{e579}', "\u{e579}");
    /// `fa-solid fa-staff-snake`.
    pub const STAFF_SNAKE: Icon = Icon::new(Style::Solid, "staff-snake", '\u{e579}', "\u{e579}");
    /// `fa-solid fa-stairs`.
    pub const STAIRS: Icon = Icon::new(Style::Solid, "stairs", '\u{e289}', "\u{e289}");
    /// `fa-solid fa-stamp`.
    pub const STAMP: Icon = Icon::new(Style::Solid, "stamp", '\u{f5bf}', "\u{f5bf}");
    /// `fa-solid fa-stapler`.
    pub const STAPLER: Icon = Icon::new(Style::Solid, "stapler", '\u{e5af}', "\u{e5af}");
    /// `fa-solid fa-star`.
    pub const STAR: Icon = Icon::new(Style::Solid, "star", '\u{f005}', "\u{f005}");
    /// `fa-solid fa-star-and-crescent`.
    pub const STAR_AND_CRESCENT: Icon =
        Icon::new(Style::Solid, "star-and-crescent", '\u{f699}', "\u{f699}");
    /// `fa-solid fa-star-half`.
    pub const STAR_HALF: Icon = Icon::new(Style::Solid, "star-half", '\u{f089}', "\u{f089}");
    /// `fa-solid fa-star-half-alt`.
    pub const STAR_HALF_ALT: Icon =
        Icon::new(Style::Solid, "star-half-alt", '\u{f5c0}', "\u{f5c0}");
    /// `fa-solid fa-star-half-stroke`.
    pub const STAR_HALF_STROKE: Icon =
        Icon::new(Style::Solid, "star-half-stroke", '\u{f5c0}', "\u{f5c0}");
    /// `fa-solid fa-star-of-david`.
    pub const STAR_OF_DAVID: Icon =
        Icon::new(Style::Solid, "star-of-david", '\u{f69a}', "\u{f69a}");
    /// `fa-solid fa-star-of-life`.
    pub const STAR_OF_LIFE: Icon = Icon::new(Style::Solid, "star-of-life", '\u{f621}', "\u{f621}");
    /// `fa-solid fa-step-backward`.
    pub const STEP_BACKWARD: Icon =
        Icon::new(Style::Solid, "step-backward", '\u{f048}', "\u{f048}");
    /// `fa-solid fa-step-forward`.
    pub const STEP_FORWARD: Icon = Icon::new(Style::Solid, "step-forward", '\u{f051}', "\u{f051}");
    /// `fa-solid fa-sterling-sign`.
    pub const STERLING_SIGN: Icon =
        Icon::new(Style::Solid, "sterling-sign", '\u{f154}', "\u{f154}");
    /// `fa-solid fa-stethoscope`.
    pub const STETHOSCOPE: Icon = Icon::new(Style::Solid, "stethoscope", '\u{f0f1}', "\u{f0f1}");
    /// `fa-solid fa-sticky-note`.
    pub const STICKY_NOTE: Icon = Icon::new(Style::Solid, "sticky-note", '\u{f249}', "\u{f249}");
    /// `fa-solid fa-stop`.
    pub const STOP: Icon = Icon::new(Style::Solid, "stop", '\u{f04d}', "\u{f04d}");
    /// `fa-solid fa-stop-circle`.
    pub const STOP_CIRCLE: Icon = Icon::new(Style::Solid, "stop-circle", '\u{f28d}', "\u{f28d}");
    /// `fa-solid fa-stopwatch`.
    pub const STOPWATCH: Icon = Icon::new(Style::Solid, "stopwatch", '\u{f2f2}', "\u{f2f2}");
    /// `fa-solid fa-stopwatch-20`.
    pub const STOPWATCH_20: Icon = Icon::new(Style::Solid, "stopwatch-20", '\u{e06f}', "\u{e06f}");
    /// `fa-solid fa-store`.
    pub const STORE: Icon = Icon::new(Style::Solid, "store", '\u{f54e}', "\u{f54e}");
    /// `fa-solid fa-store-alt`.
    pub const STORE_ALT: Icon = Icon::new(Style::Solid, "store-alt", '\u{f54f}', "\u{f54f}");
    /// `fa-solid fa-store-alt-slash`.
    pub const STORE_ALT_SLASH: Icon =
        Icon::new(Style::Solid, "store-alt-slash", '\u{e070}', "\u{e070}");
    /// `fa-solid fa-store-slash`.
    pub const STORE_SLASH: Icon = Icon::new(Style::Solid, "store-slash", '\u{e071}', "\u{e071}");
    /// `fa-solid fa-stream`.
    pub const STREAM: Icon = Icon::new(Style::Solid, "stream", '\u{f550}', "\u{f550}");
    /// `fa-solid fa-street-view`.
    pub const STREET_VIEW: Icon = Icon::new(Style::Solid, "street-view", '\u{f21d}', "\u{f21d}");
    /// `fa-solid fa-strikethrough`.
    pub const STRIKETHROUGH: Icon =
        Icon::new(Style::Solid, "strikethrough", '\u{f0cc}', "\u{f0cc}");
    /// `fa-solid fa-stroopwafel`.
    pub const STROOPWAFEL: Icon = Icon::new(Style::Solid, "stroopwafel", '\u{f551}', "\u{f551}");
    /// `fa-solid fa-subscript`.
    pub const SUBSCRIPT: Icon = Icon::new(Style::Solid, "subscript", '\u{f12c}', "\u{f12c}");
    /// `fa-solid fa-subtract`.
    pub const SUBTRACT: Icon = Icon::new(Style::Solid, "subtract", '\u{f068}', "\u{f068}");
    /// `fa-solid fa-subway`.
    pub const SUBWAY: Icon = Icon::new(Style::Solid, "subway", '\u{f239}', "\u{f239}");
    /// `fa-solid fa-suitcase`.
    pub const SUITCASE: Icon = Icon::new(Style::Solid, "suitcase", '\u{f0f2}', "\u{f0f2}");
    /// `fa-solid fa-suitcase-medical`.
    pub const SUITCASE_MEDICAL: Icon =
        Icon::new(Style::Solid, "suitcase-medical", '\u{f0fa}', "\u{f0fa}");
    /// `fa-solid fa-suitcase-rolling`.
    pub const SUITCASE_ROLLING: Icon =
        Icon::new(Style::Solid, "suitcase-rolling", '\u{f5c1}', "\u{f5c1}");
    /// `fa-solid fa-sun`.
    pub const SUN: Icon = Icon::new(Style::Solid, "sun", '\u{f185}', "\u{f185}");
    /// `fa-solid fa-sun-plant-wilt`.
    pub const SUN_PLANT_WILT: Icon =
        Icon::new(Style::Solid, "sun-plant-wilt", '\u{e57a}', "\u{e57a}");
    /// `fa-solid fa-superscript`.
    pub const SUPERSCRIPT: Icon = Icon::new(Style::Solid, "superscript", '\u{f12b}', "\u{f12b}");
    /// `fa-solid fa-surprise`.
    pub const SURPRISE: Icon = Icon::new(Style::Solid, "surprise", '\u{f5c2}', "\u{f5c2}");
    /// `fa-solid fa-swatchbook`.
    pub const SWATCHBOOK: Icon = Icon::new(Style::Solid, "swatchbook", '\u{f5c3}', "\u{f5c3}");
    /// `fa-solid fa-swimmer`.
    pub const SWIMMER: Icon = Icon::new(Style::Solid, "swimmer", '\u{f5c4}', "\u{f5c4}");
    /// `fa-solid fa-swimming-pool`.
    pub const SWIMMING_POOL: Icon =
        Icon::new(Style::Solid, "swimming-pool", '\u{f5c5}', "\u{f5c5}");
    /// `fa-solid fa-synagogue`.
    pub const SYNAGOGUE: Icon = Icon::new(Style::Solid, "synagogue", '\u{f69b}', "\u{f69b}");
    /// `fa-solid fa-sync`.
    pub const SYNC: Icon = Icon::new(Style::Solid, "sync", '\u{f021}', "\u{f021}");
    /// `fa-solid fa-sync-alt`.
    pub const SYNC_ALT: Icon = Icon::new(Style::Solid, "sync-alt", '\u{f2f1}', "\u{f2f1}");
    /// `fa-solid fa-syringe`.
    pub const SYRINGE: Icon = Icon::new(Style::Solid, "syringe", '\u{f48e}', "\u{f48e}");
    /// `fa-solid fa-t`.
    pub const T: Icon = Icon::new(Style::Solid, "t", '\u{54}', "\u{54}");
    /// `fa-solid fa-t-shirt`.
    pub const T_SHIRT: Icon = Icon::new(Style::Solid, "t-shirt", '\u{f553}', "\u{f553}");
    /// `fa-solid fa-table`.
    pub const TABLE: Icon = Icon::new(Style::Solid, "table", '\u{f0ce}', "\u{f0ce}");
    /// `fa-solid fa-table-cells`.
    pub const TABLE_CELLS: Icon = Icon::new(Style::Solid, "table-cells", '\u{f00a}', "\u{f00a}");
    /// `fa-solid fa-table-cells-column-lock`.
    pub const TABLE_CELLS_COLUMN_LOCK: Icon = Icon::new(
        Style::Solid,
        "table-cells-column-lock",
        '\u{e678}',
        "\u{e678}",
    );
    /// `fa-solid fa-table-cells-large`.
    pub const TABLE_CELLS_LARGE: Icon =
        Icon::new(Style::Solid, "table-cells-large", '\u{f009}', "\u{f009}");
    /// `fa-solid fa-table-cells-row-lock`.
    pub const TABLE_CELLS_ROW_LOCK: Icon =
        Icon::new(Style::Solid, "table-cells-row-lock", '\u{e67a}', "\u{e67a}");
    /// `fa-solid fa-table-cells-row-unlock`.
    pub const TABLE_CELLS_ROW_UNLOCK: Icon = Icon::new(
        Style::Solid,
        "table-cells-row-unlock",
        '\u{e691}',
        "\u{e691}",
    );
    /// `fa-solid fa-table-columns`.
    pub const TABLE_COLUMNS: Icon =
        Icon::new(Style::Solid, "table-columns", '\u{f0db}', "\u{f0db}");
    /// `fa-solid fa-table-list`.
    pub const TABLE_LIST: Icon = Icon::new(Style::Solid, "table-list", '\u{f00b}', "\u{f00b}");
    /// `fa-solid fa-table-tennis`.
    pub const TABLE_TENNIS: Icon = Icon::new(Style::Solid, "table-tennis", '\u{f45d}', "\u{f45d}");
    /// `fa-solid fa-table-tennis-paddle-ball`.
    pub const TABLE_TENNIS_PADDLE_BALL: Icon = Icon::new(
        Style::Solid,
        "table-tennis-paddle-ball",
        '\u{f45d}',
        "\u{f45d}",
    );
    /// `fa-solid fa-tablet`.
    pub const TABLET: Icon = Icon::new(Style::Solid, "tablet", '\u{f3fb}', "\u{f3fb}");
    /// `fa-solid fa-tablet-alt`.
    pub const TABLET_ALT: Icon = Icon::new(Style::Solid, "tablet-alt", '\u{f3fa}', "\u{f3fa}");
    /// `fa-solid fa-tablet-android`.
    pub const TABLET_ANDROID: Icon =
        Icon::new(Style::Solid, "tablet-android", '\u{f3fb}', "\u{f3fb}");
    /// `fa-solid fa-tablet-button`.
    pub const TABLET_BUTTON: Icon =
        Icon::new(Style::Solid, "tablet-button", '\u{f10a}', "\u{f10a}");
    /// `fa-solid fa-tablet-screen-button`.
    pub const TABLET_SCREEN_BUTTON: Icon =
        Icon::new(Style::Solid, "tablet-screen-button", '\u{f3fa}', "\u{f3fa}");
    /// `fa-solid fa-tablets`.
    pub const TABLETS: Icon = Icon::new(Style::Solid, "tablets", '\u{f490}', "\u{f490}");
    /// `fa-solid fa-tachograph-digital`.
    pub const TACHOGRAPH_DIGITAL: Icon =
        Icon::new(Style::Solid, "tachograph-digital", '\u{f566}', "\u{f566}");
    /// `fa-solid fa-tachometer`.
    pub const TACHOMETER: Icon = Icon::new(Style::Solid, "tachometer", '\u{f62a}', "\u{f62a}");
    /// `fa-solid fa-tachometer-alt`.
    pub const TACHOMETER_ALT: Icon =
        Icon::new(Style::Solid, "tachometer-alt", '\u{f625}', "\u{f625}");
    /// `fa-solid fa-tachometer-alt-average`.
    pub const TACHOMETER_ALT_AVERAGE: Icon = Icon::new(
        Style::Solid,
        "tachometer-alt-average",
        '\u{f624}',
        "\u{f624}",
    );
    /// `fa-solid fa-tachometer-alt-fast`.
    pub const TACHOMETER_ALT_FAST: Icon =
        Icon::new(Style::Solid, "tachometer-alt-fast", '\u{f625}', "\u{f625}");
    /// `fa-solid fa-tachometer-average`.
    pub const TACHOMETER_AVERAGE: Icon =
        Icon::new(Style::Solid, "tachometer-average", '\u{f629}', "\u{f629}");
    /// `fa-solid fa-tachometer-fast`.
    pub const TACHOMETER_FAST: Icon =
        Icon::new(Style::Solid, "tachometer-fast", '\u{f62a}', "\u{f62a}");
    /// `fa-solid fa-tag`.
    pub const TAG: Icon = Icon::new(Style::Solid, "tag", '\u{f02b}', "\u{f02b}");
    /// `fa-solid fa-tags`.
    pub const TAGS: Icon = Icon::new(Style::Solid, "tags", '\u{f02c}', "\u{f02c}");
    /// `fa-solid fa-tanakh`.
    pub const TANAKH: Icon = Icon::new(Style::Solid, "tanakh", '\u{f827}', "\u{f827}");
    /// `fa-solid fa-tape`.
    pub const TAPE: Icon = Icon::new(Style::Solid, "tape", '\u{f4db}', "\u{f4db}");
    /// `fa-solid fa-tarp`.
    pub const TARP: Icon = Icon::new(Style::Solid, "tarp", '\u{e57b}', "\u{e57b}");
    /// `fa-solid fa-tarp-droplet`.
    pub const TARP_DROPLET: Icon = Icon::new(Style::Solid, "tarp-droplet", '\u{e57c}', "\u{e57c}");
    /// `fa-solid fa-tasks`.
    pub const TASKS: Icon = Icon::new(Style::Solid, "tasks", '\u{f0ae}', "\u{f0ae}");
    /// `fa-solid fa-tasks-alt`.
    pub const TASKS_ALT: Icon = Icon::new(Style::Solid, "tasks-alt", '\u{f828}', "\u{f828}");
    /// `fa-solid fa-taurus`.
    pub const TAURUS: Icon = Icon::new(Style::Solid, "taurus", '\u{e84f}', "\u{e84f}");
    /// `fa-solid fa-taxi`.
    pub const TAXI: Icon = Icon::new(Style::Solid, "taxi", '\u{f1ba}', "\u{f1ba}");
    /// `fa-solid fa-teeth`.
    pub const TEETH: Icon = Icon::new(Style::Solid, "teeth", '\u{f62e}', "\u{f62e}");
    /// `fa-solid fa-teeth-open`.
    pub const TEETH_OPEN: Icon = Icon::new(Style::Solid, "teeth-open", '\u{f62f}', "\u{f62f}");
    /// `fa-solid fa-teletype`.
    pub const TELETYPE: Icon = Icon::new(Style::Solid, "teletype", '\u{f1e4}', "\u{f1e4}");
    /// `fa-solid fa-television`.
    pub const TELEVISION: Icon = Icon::new(Style::Solid, "television", '\u{f26c}', "\u{f26c}");
    /// `fa-solid fa-temperature-0`.
    pub const TEMPERATURE_0: Icon =
        Icon::new(Style::Solid, "temperature-0", '\u{f2cb}', "\u{f2cb}");
    /// `fa-solid fa-temperature-1`.
    pub const TEMPERATURE_1: Icon =
        Icon::new(Style::Solid, "temperature-1", '\u{f2ca}', "\u{f2ca}");
    /// `fa-solid fa-temperature-2`.
    pub const TEMPERATURE_2: Icon =
        Icon::new(Style::Solid, "temperature-2", '\u{f2c9}', "\u{f2c9}");
    /// `fa-solid fa-temperature-3`.
    pub const TEMPERATURE_3: Icon =
        Icon::new(Style::Solid, "temperature-3", '\u{f2c8}', "\u{f2c8}");
    /// `fa-solid fa-temperature-4`.
    pub const TEMPERATURE_4: Icon =
        Icon::new(Style::Solid, "temperature-4", '\u{f2c7}', "\u{f2c7}");
    /// `fa-solid fa-temperature-arrow-down`.
    pub const TEMPERATURE_ARROW_DOWN: Icon = Icon::new(
        Style::Solid,
        "temperature-arrow-down",
        '\u{e03f}',
        "\u{e03f}",
    );
    /// `fa-solid fa-temperature-arrow-up`.
    pub const TEMPERATURE_ARROW_UP: Icon =
        Icon::new(Style::Solid, "temperature-arrow-up", '\u{e040}', "\u{e040}");
    /// `fa-solid fa-temperature-down`.
    pub const TEMPERATURE_DOWN: Icon =
        Icon::new(Style::Solid, "temperature-down", '\u{e03f}', "\u{e03f}");
    /// `fa-solid fa-temperature-empty`.
    pub const TEMPERATURE_EMPTY: Icon =
        Icon::new(Style::Solid, "temperature-empty", '\u{f2cb}', "\u{f2cb}");
    /// `fa-solid fa-temperature-full`.
    pub const TEMPERATURE_FULL: Icon =
        Icon::new(Style::Solid, "temperature-full", '\u{f2c7}', "\u{f2c7}");
    /// `fa-solid fa-temperature-half`.
    pub const TEMPERATURE_HALF: Icon =
        Icon::new(Style::Solid, "temperature-half", '\u{f2c9}', "\u{f2c9}");
    /// `fa-solid fa-temperature-high`.
    pub const TEMPERATURE_HIGH: Icon =
        Icon::new(Style::Solid, "temperature-high", '\u{f769}', "\u{f769}");
    /// `fa-solid fa-temperature-low`.
    pub const TEMPERATURE_LOW: Icon =
        Icon::new(Style::Solid, "temperature-low", '\u{f76b}', "\u{f76b}");
    /// `fa-solid fa-temperature-quarter`.
    pub const TEMPERATURE_QUARTER: Icon =
        Icon::new(Style::Solid, "temperature-quarter", '\u{f2ca}', "\u{f2ca}");
    /// `fa-solid fa-temperature-three-quarters`.
    pub const TEMPERATURE_THREE_QUARTERS: Icon = Icon::new(
        Style::Solid,
        "temperature-three-quarters",
        '\u{f2c8}',
        "\u{f2c8}",
    );
    /// `fa-solid fa-temperature-up`.
    pub const TEMPERATURE_UP: Icon =
        Icon::new(Style::Solid, "temperature-up", '\u{e040}', "\u{e040}");
    /// `fa-solid fa-tenge`.
    pub const TENGE: Icon = Icon::new(Style::Solid, "tenge", '\u{f7d7}', "\u{f7d7}");
    /// `fa-solid fa-tenge-sign`.
    pub const TENGE_SIGN: Icon = Icon::new(Style::Solid, "tenge-sign", '\u{f7d7}', "\u{f7d7}");
    /// `fa-solid fa-tent`.
    pub const TENT: Icon = Icon::new(Style::Solid, "tent", '\u{e57d}', "\u{e57d}");
    /// `fa-solid fa-tent-arrow-down-to-line`.
    pub const TENT_ARROW_DOWN_TO_LINE: Icon = Icon::new(
        Style::Solid,
        "tent-arrow-down-to-line",
        '\u{e57e}',
        "\u{e57e}",
    );
    /// `fa-solid fa-tent-arrow-left-right`.
    pub const TENT_ARROW_LEFT_RIGHT: Icon = Icon::new(
        Style::Solid,
        "tent-arrow-left-right",
        '\u{e57f}',
        "\u{e57f}",
    );
    /// `fa-solid fa-tent-arrow-turn-left`.
    pub const TENT_ARROW_TURN_LEFT: Icon =
        Icon::new(Style::Solid, "tent-arrow-turn-left", '\u{e580}', "\u{e580}");
    /// `fa-solid fa-tent-arrows-down`.
    pub const TENT_ARROWS_DOWN: Icon =
        Icon::new(Style::Solid, "tent-arrows-down", '\u{e581}', "\u{e581}");
    /// `fa-solid fa-tents`.
    pub const TENTS: Icon = Icon::new(Style::Solid, "tents", '\u{e582}', "\u{e582}");
    /// `fa-solid fa-terminal`.
    pub const TERMINAL: Icon = Icon::new(Style::Solid, "terminal", '\u{f120}', "\u{f120}");
    /// `fa-solid fa-text-height`.
    pub const TEXT_HEIGHT: Icon = Icon::new(Style::Solid, "text-height", '\u{f034}', "\u{f034}");
    /// `fa-solid fa-text-slash`.
    pub const TEXT_SLASH: Icon = Icon::new(Style::Solid, "text-slash", '\u{f87d}', "\u{f87d}");
    /// `fa-solid fa-text-width`.
    pub const TEXT_WIDTH: Icon = Icon::new(Style::Solid, "text-width", '\u{f035}', "\u{f035}");
    /// `fa-solid fa-th`.
    pub const TH: Icon = Icon::new(Style::Solid, "th", '\u{f00a}', "\u{f00a}");
    /// `fa-solid fa-th-large`.
    pub const TH_LARGE: Icon = Icon::new(Style::Solid, "th-large", '\u{f009}', "\u{f009}");
    /// `fa-solid fa-th-list`.
    pub const TH_LIST: Icon = Icon::new(Style::Solid, "th-list", '\u{f00b}', "\u{f00b}");
    /// `fa-solid fa-theater-masks`.
    pub const THEATER_MASKS: Icon =
        Icon::new(Style::Solid, "theater-masks", '\u{f630}', "\u{f630}");
    /// `fa-solid fa-thermometer`.
    pub const THERMOMETER: Icon = Icon::new(Style::Solid, "thermometer", '\u{f491}', "\u{f491}");
    /// `fa-solid fa-thermometer-0`.
    pub const THERMOMETER_0: Icon =
        Icon::new(Style::Solid, "thermometer-0", '\u{f2cb}', "\u{f2cb}");
    /// `fa-solid fa-thermometer-1`.
    pub const THERMOMETER_1: Icon =
        Icon::new(Style::Solid, "thermometer-1", '\u{f2ca}', "\u{f2ca}");
    /// `fa-solid fa-thermometer-2`.
    pub const THERMOMETER_2: Icon =
        Icon::new(Style::Solid, "thermometer-2", '\u{f2c9}', "\u{f2c9}");
    /// `fa-solid fa-thermometer-3`.
    pub const THERMOMETER_3: Icon =
        Icon::new(Style::Solid, "thermometer-3", '\u{f2c8}', "\u{f2c8}");
    /// `fa-solid fa-thermometer-4`.
    pub const THERMOMETER_4: Icon =
        Icon::new(Style::Solid, "thermometer-4", '\u{f2c7}', "\u{f2c7}");
    /// `fa-solid fa-thermometer-empty`.
    pub const THERMOMETER_EMPTY: Icon =
        Icon::new(Style::Solid, "thermometer-empty", '\u{f2cb}', "\u{f2cb}");
    /// `fa-solid fa-thermometer-full`.
    pub const THERMOMETER_FULL: Icon =
        Icon::new(Style::Solid, "thermometer-full", '\u{f2c7}', "\u{f2c7}");
    /// `fa-solid fa-thermometer-half`.
    pub const THERMOMETER_HALF: Icon =
        Icon::new(Style::Solid, "thermometer-half", '\u{f2c9}', "\u{f2c9}");
    /// `fa-solid fa-thermometer-quarter`.
    pub const THERMOMETER_QUARTER: Icon =
        Icon::new(Style::Solid, "thermometer-quarter", '\u{f2ca}', "\u{f2ca}");
    /// `fa-solid fa-thermometer-three-quarters`.
    pub const THERMOMETER_THREE_QUARTERS: Icon = Icon::new(
        Style::Solid,
        "thermometer-three-quarters",
        '\u{f2c8}',
        "\u{f2c8}",
    );
    /// `fa-solid fa-thumb-tack`.
    pub const THUMB_TACK: Icon = Icon::new(Style::Solid, "thumb-tack", '\u{f08d}', "\u{f08d}");
    /// `fa-solid fa-thumb-tack-slash`.
    pub const THUMB_TACK_SLASH: Icon =
        Icon::new(Style::Solid, "thumb-tack-slash", '\u{e68f}', "\u{e68f}");
    /// `fa-solid fa-thumbs-down`.
    pub const THUMBS_DOWN: Icon = Icon::new(Style::Solid, "thumbs-down", '\u{f165}', "\u{f165}");
    /// `fa-solid fa-thumbs-up`.
    pub const THUMBS_UP: Icon = Icon::new(Style::Solid, "thumbs-up", '\u{f164}', "\u{f164}");
    /// `fa-solid fa-thumbtack`.
    pub const THUMBTACK: Icon = Icon::new(Style::Solid, "thumbtack", '\u{f08d}', "\u{f08d}");
    /// `fa-solid fa-thumbtack-slash`.
    pub const THUMBTACK_SLASH: Icon =
        Icon::new(Style::Solid, "thumbtack-slash", '\u{e68f}', "\u{e68f}");
    /// `fa-solid fa-thunderstorm`.
    pub const THUNDERSTORM: Icon = Icon::new(Style::Solid, "thunderstorm", '\u{f76c}', "\u{f76c}");
    /// `fa-solid fa-ticket`.
    pub const TICKET: Icon = Icon::new(Style::Solid, "ticket", '\u{f145}', "\u{f145}");
    /// `fa-solid fa-ticket-alt`.
    pub const TICKET_ALT: Icon = Icon::new(Style::Solid, "ticket-alt", '\u{f3ff}', "\u{f3ff}");
    /// `fa-solid fa-ticket-simple`.
    pub const TICKET_SIMPLE: Icon =
        Icon::new(Style::Solid, "ticket-simple", '\u{f3ff}', "\u{f3ff}");
    /// `fa-solid fa-timeline`.
    pub const TIMELINE: Icon = Icon::new(Style::Solid, "timeline", '\u{e29c}', "\u{e29c}");
    /// `fa-solid fa-times`.
    pub const TIMES: Icon = Icon::new(Style::Solid, "times", '\u{f00d}', "\u{f00d}");
    /// `fa-solid fa-times-circle`.
    pub const TIMES_CIRCLE: Icon = Icon::new(Style::Solid, "times-circle", '\u{f057}', "\u{f057}");
    /// `fa-solid fa-times-rectangle`.
    pub const TIMES_RECTANGLE: Icon =
        Icon::new(Style::Solid, "times-rectangle", '\u{f410}', "\u{f410}");
    /// `fa-solid fa-times-square`.
    pub const TIMES_SQUARE: Icon = Icon::new(Style::Solid, "times-square", '\u{f2d3}', "\u{f2d3}");
    /// `fa-solid fa-tint`.
    pub const TINT: Icon = Icon::new(Style::Solid, "tint", '\u{f043}', "\u{f043}");
    /// `fa-solid fa-tint-slash`.
    pub const TINT_SLASH: Icon = Icon::new(Style::Solid, "tint-slash", '\u{f5c7}', "\u{f5c7}");
    /// `fa-solid fa-tired`.
    pub const TIRED: Icon = Icon::new(Style::Solid, "tired", '\u{f5c8}', "\u{f5c8}");
    /// `fa-solid fa-toggle-off`.
    pub const TOGGLE_OFF: Icon = Icon::new(Style::Solid, "toggle-off", '\u{f204}', "\u{f204}");
    /// `fa-solid fa-toggle-on`.
    pub const TOGGLE_ON: Icon = Icon::new(Style::Solid, "toggle-on", '\u{f205}', "\u{f205}");
    /// `fa-solid fa-toilet`.
    pub const TOILET: Icon = Icon::new(Style::Solid, "toilet", '\u{f7d8}', "\u{f7d8}");
    /// `fa-solid fa-toilet-paper`.
    pub const TOILET_PAPER: Icon = Icon::new(Style::Solid, "toilet-paper", '\u{f71e}', "\u{f71e}");
    /// `fa-solid fa-toilet-paper-alt`.
    pub const TOILET_PAPER_ALT: Icon =
        Icon::new(Style::Solid, "toilet-paper-alt", '\u{f71e}', "\u{f71e}");
    /// `fa-solid fa-toilet-paper-blank`.
    pub const TOILET_PAPER_BLANK: Icon =
        Icon::new(Style::Solid, "toilet-paper-blank", '\u{f71e}', "\u{f71e}");
    /// `fa-solid fa-toilet-paper-slash`.
    pub const TOILET_PAPER_SLASH: Icon =
        Icon::new(Style::Solid, "toilet-paper-slash", '\u{e072}', "\u{e072}");
    /// `fa-solid fa-toilet-portable`.
    pub const TOILET_PORTABLE: Icon =
        Icon::new(Style::Solid, "toilet-portable", '\u{e583}', "\u{e583}");
    /// `fa-solid fa-toilets-portable`.
    pub const TOILETS_PORTABLE: Icon =
        Icon::new(Style::Solid, "toilets-portable", '\u{e584}', "\u{e584}");
    /// `fa-solid fa-toolbox`.
    pub const TOOLBOX: Icon = Icon::new(Style::Solid, "toolbox", '\u{f552}', "\u{f552}");
    /// `fa-solid fa-tools`.
    pub const TOOLS: Icon = Icon::new(Style::Solid, "tools", '\u{f7d9}', "\u{f7d9}");
    /// `fa-solid fa-tooth`.
    pub const TOOTH: Icon = Icon::new(Style::Solid, "tooth", '\u{f5c9}', "\u{f5c9}");
    /// `fa-solid fa-torah`.
    pub const TORAH: Icon = Icon::new(Style::Solid, "torah", '\u{f6a0}', "\u{f6a0}");
    /// `fa-solid fa-torii-gate`.
    pub const TORII_GATE: Icon = Icon::new(Style::Solid, "torii-gate", '\u{f6a1}', "\u{f6a1}");
    /// `fa-solid fa-tornado`.
    pub const TORNADO: Icon = Icon::new(Style::Solid, "tornado", '\u{f76f}', "\u{f76f}");
    /// `fa-solid fa-tower-broadcast`.
    pub const TOWER_BROADCAST: Icon =
        Icon::new(Style::Solid, "tower-broadcast", '\u{f519}', "\u{f519}");
    /// `fa-solid fa-tower-cell`.
    pub const TOWER_CELL: Icon = Icon::new(Style::Solid, "tower-cell", '\u{e585}', "\u{e585}");
    /// `fa-solid fa-tower-observation`.
    pub const TOWER_OBSERVATION: Icon =
        Icon::new(Style::Solid, "tower-observation", '\u{e586}', "\u{e586}");
    /// `fa-solid fa-tractor`.
    pub const TRACTOR: Icon = Icon::new(Style::Solid, "tractor", '\u{f722}', "\u{f722}");
    /// `fa-solid fa-trademark`.
    pub const TRADEMARK: Icon = Icon::new(Style::Solid, "trademark", '\u{f25c}', "\u{f25c}");
    /// `fa-solid fa-traffic-light`.
    pub const TRAFFIC_LIGHT: Icon =
        Icon::new(Style::Solid, "traffic-light", '\u{f637}', "\u{f637}");
    /// `fa-solid fa-trailer`.
    pub const TRAILER: Icon = Icon::new(Style::Solid, "trailer", '\u{e041}', "\u{e041}");
    /// `fa-solid fa-train`.
    pub const TRAIN: Icon = Icon::new(Style::Solid, "train", '\u{f238}', "\u{f238}");
    /// `fa-solid fa-train-subway`.
    pub const TRAIN_SUBWAY: Icon = Icon::new(Style::Solid, "train-subway", '\u{f239}', "\u{f239}");
    /// `fa-solid fa-train-tram`.
    pub const TRAIN_TRAM: Icon = Icon::new(Style::Solid, "train-tram", '\u{e5b4}', "\u{e5b4}");
    /// `fa-solid fa-tram`.
    pub const TRAM: Icon = Icon::new(Style::Solid, "tram", '\u{f7da}', "\u{f7da}");
    /// `fa-solid fa-transgender`.
    pub const TRANSGENDER: Icon = Icon::new(Style::Solid, "transgender", '\u{f225}', "\u{f225}");
    /// `fa-solid fa-transgender-alt`.
    pub const TRANSGENDER_ALT: Icon =
        Icon::new(Style::Solid, "transgender-alt", '\u{f225}', "\u{f225}");
    /// `fa-solid fa-trash`.
    pub const TRASH: Icon = Icon::new(Style::Solid, "trash", '\u{f1f8}', "\u{f1f8}");
    /// `fa-solid fa-trash-alt`.
    pub const TRASH_ALT: Icon = Icon::new(Style::Solid, "trash-alt", '\u{f2ed}', "\u{f2ed}");
    /// `fa-solid fa-trash-arrow-up`.
    pub const TRASH_ARROW_UP: Icon =
        Icon::new(Style::Solid, "trash-arrow-up", '\u{f829}', "\u{f829}");
    /// `fa-solid fa-trash-can`.
    pub const TRASH_CAN: Icon = Icon::new(Style::Solid, "trash-can", '\u{f2ed}', "\u{f2ed}");
    /// `fa-solid fa-trash-can-arrow-up`.
    pub const TRASH_CAN_ARROW_UP: Icon =
        Icon::new(Style::Solid, "trash-can-arrow-up", '\u{f82a}', "\u{f82a}");
    /// `fa-solid fa-trash-restore`.
    pub const TRASH_RESTORE: Icon =
        Icon::new(Style::Solid, "trash-restore", '\u{f829}', "\u{f829}");
    /// `fa-solid fa-trash-restore-alt`.
    pub const TRASH_RESTORE_ALT: Icon =
        Icon::new(Style::Solid, "trash-restore-alt", '\u{f82a}', "\u{f82a}");
    /// `fa-solid fa-tree`.
    pub const TREE: Icon = Icon::new(Style::Solid, "tree", '\u{f1bb}', "\u{f1bb}");
    /// `fa-solid fa-tree-city`.
    pub const TREE_CITY: Icon = Icon::new(Style::Solid, "tree-city", '\u{e587}', "\u{e587}");
    /// `fa-solid fa-triangle-circle-square`.
    pub const TRIANGLE_CIRCLE_SQUARE: Icon = Icon::new(
        Style::Solid,
        "triangle-circle-square",
        '\u{f61f}',
        "\u{f61f}",
    );
    /// `fa-solid fa-triangle-exclamation`.
    pub const TRIANGLE_EXCLAMATION: Icon =
        Icon::new(Style::Solid, "triangle-exclamation", '\u{f071}', "\u{f071}");
    /// `fa-solid fa-trophy`.
    pub const TROPHY: Icon = Icon::new(Style::Solid, "trophy", '\u{f091}', "\u{f091}");
    /// `fa-solid fa-trowel`.
    pub const TROWEL: Icon = Icon::new(Style::Solid, "trowel", '\u{e589}', "\u{e589}");
    /// `fa-solid fa-trowel-bricks`.
    pub const TROWEL_BRICKS: Icon =
        Icon::new(Style::Solid, "trowel-bricks", '\u{e58a}', "\u{e58a}");
    /// `fa-solid fa-truck`.
    pub const TRUCK: Icon = Icon::new(Style::Solid, "truck", '\u{f0d1}', "\u{f0d1}");
    /// `fa-solid fa-truck-arrow-right`.
    pub const TRUCK_ARROW_RIGHT: Icon =
        Icon::new(Style::Solid, "truck-arrow-right", '\u{e58b}', "\u{e58b}");
    /// `fa-solid fa-truck-droplet`.
    pub const TRUCK_DROPLET: Icon =
        Icon::new(Style::Solid, "truck-droplet", '\u{e58c}', "\u{e58c}");
    /// `fa-solid fa-truck-fast`.
    pub const TRUCK_FAST: Icon = Icon::new(Style::Solid, "truck-fast", '\u{f48b}', "\u{f48b}");
    /// `fa-solid fa-truck-field`.
    pub const TRUCK_FIELD: Icon = Icon::new(Style::Solid, "truck-field", '\u{e58d}', "\u{e58d}");
    /// `fa-solid fa-truck-field-un`.
    pub const TRUCK_FIELD_UN: Icon =
        Icon::new(Style::Solid, "truck-field-un", '\u{e58e}', "\u{e58e}");
    /// `fa-solid fa-truck-front`.
    pub const TRUCK_FRONT: Icon = Icon::new(Style::Solid, "truck-front", '\u{e2b7}', "\u{e2b7}");
    /// `fa-solid fa-truck-loading`.
    pub const TRUCK_LOADING: Icon =
        Icon::new(Style::Solid, "truck-loading", '\u{f4de}', "\u{f4de}");
    /// `fa-solid fa-truck-medical`.
    pub const TRUCK_MEDICAL: Icon =
        Icon::new(Style::Solid, "truck-medical", '\u{f0f9}', "\u{f0f9}");
    /// `fa-solid fa-truck-monster`.
    pub const TRUCK_MONSTER: Icon =
        Icon::new(Style::Solid, "truck-monster", '\u{f63b}', "\u{f63b}");
    /// `fa-solid fa-truck-moving`.
    pub const TRUCK_MOVING: Icon = Icon::new(Style::Solid, "truck-moving", '\u{f4df}', "\u{f4df}");
    /// `fa-solid fa-truck-pickup`.
    pub const TRUCK_PICKUP: Icon = Icon::new(Style::Solid, "truck-pickup", '\u{f63c}', "\u{f63c}");
    /// `fa-solid fa-truck-plane`.
    pub const TRUCK_PLANE: Icon = Icon::new(Style::Solid, "truck-plane", '\u{e58f}', "\u{e58f}");
    /// `fa-solid fa-truck-ramp-box`.
    pub const TRUCK_RAMP_BOX: Icon =
        Icon::new(Style::Solid, "truck-ramp-box", '\u{f4de}', "\u{f4de}");
    /// `fa-solid fa-try`.
    pub const TRY: Icon = Icon::new(Style::Solid, "try", '\u{e2bb}', "\u{e2bb}");
    /// `fa-solid fa-tshirt`.
    pub const TSHIRT: Icon = Icon::new(Style::Solid, "tshirt", '\u{f553}', "\u{f553}");
    /// `fa-solid fa-tty`.
    pub const TTY: Icon = Icon::new(Style::Solid, "tty", '\u{f1e4}', "\u{f1e4}");
    /// `fa-solid fa-turkish-lira`.
    pub const TURKISH_LIRA: Icon = Icon::new(Style::Solid, "turkish-lira", '\u{e2bb}', "\u{e2bb}");
    /// `fa-solid fa-turkish-lira-sign`.
    pub const TURKISH_LIRA_SIGN: Icon =
        Icon::new(Style::Solid, "turkish-lira-sign", '\u{e2bb}', "\u{e2bb}");
    /// `fa-solid fa-turn-down`.
    pub const TURN_DOWN: Icon = Icon::new(Style::Solid, "turn-down", '\u{f3be}', "\u{f3be}");
    /// `fa-solid fa-turn-up`.
    pub const TURN_UP: Icon = Icon::new(Style::Solid, "turn-up", '\u{f3bf}', "\u{f3bf}");
    /// `fa-solid fa-tv`.
    pub const TV: Icon = Icon::new(Style::Solid, "tv", '\u{f26c}', "\u{f26c}");
    /// `fa-solid fa-tv-alt`.
    pub const TV_ALT: Icon = Icon::new(Style::Solid, "tv-alt", '\u{f26c}', "\u{f26c}");
    /// `fa-solid fa-u`.
    pub const U: Icon = Icon::new(Style::Solid, "u", '\u{55}', "\u{55}");
    /// `fa-solid fa-umbrella`.
    pub const UMBRELLA: Icon = Icon::new(Style::Solid, "umbrella", '\u{f0e9}', "\u{f0e9}");
    /// `fa-solid fa-umbrella-beach`.
    pub const UMBRELLA_BEACH: Icon =
        Icon::new(Style::Solid, "umbrella-beach", '\u{f5ca}', "\u{f5ca}");
    /// `fa-solid fa-underline`.
    pub const UNDERLINE: Icon = Icon::new(Style::Solid, "underline", '\u{f0cd}', "\u{f0cd}");
    /// `fa-solid fa-undo`.
    pub const UNDO: Icon = Icon::new(Style::Solid, "undo", '\u{f0e2}', "\u{f0e2}");
    /// `fa-solid fa-undo-alt`.
    pub const UNDO_ALT: Icon = Icon::new(Style::Solid, "undo-alt", '\u{f2ea}', "\u{f2ea}");
    /// `fa-solid fa-universal-access`.
    pub const UNIVERSAL_ACCESS: Icon =
        Icon::new(Style::Solid, "universal-access", '\u{f29a}', "\u{f29a}");
    /// `fa-solid fa-university`.
    pub const UNIVERSITY: Icon = Icon::new(Style::Solid, "university", '\u{f19c}', "\u{f19c}");
    /// `fa-solid fa-unlink`.
    pub const UNLINK: Icon = Icon::new(Style::Solid, "unlink", '\u{f127}', "\u{f127}");
    /// `fa-solid fa-unlock`.
    pub const UNLOCK: Icon = Icon::new(Style::Solid, "unlock", '\u{f09c}', "\u{f09c}");
    /// `fa-solid fa-unlock-alt`.
    pub const UNLOCK_ALT: Icon = Icon::new(Style::Solid, "unlock-alt", '\u{f13e}', "\u{f13e}");
    /// `fa-solid fa-unlock-keyhole`.
    pub const UNLOCK_KEYHOLE: Icon =
        Icon::new(Style::Solid, "unlock-keyhole", '\u{f13e}', "\u{f13e}");
    /// `fa-solid fa-unsorted`.
    pub const UNSORTED: Icon = Icon::new(Style::Solid, "unsorted", '\u{f0dc}', "\u{f0dc}");
    /// `fa-solid fa-up-down`.
    pub const UP_DOWN: Icon = Icon::new(Style::Solid, "up-down", '\u{f338}', "\u{f338}");
    /// `fa-solid fa-up-down-left-right`.
    pub const UP_DOWN_LEFT_RIGHT: Icon =
        Icon::new(Style::Solid, "up-down-left-right", '\u{f0b2}', "\u{f0b2}");
    /// `fa-solid fa-up-long`.
    pub const UP_LONG: Icon = Icon::new(Style::Solid, "up-long", '\u{f30c}', "\u{f30c}");
    /// `fa-solid fa-up-right-and-down-left-from-center`.
    pub const UP_RIGHT_AND_DOWN_LEFT_FROM_CENTER: Icon = Icon::new(
        Style::Solid,
        "up-right-and-down-left-from-center",
        '\u{f424}',
        "\u{f424}",
    );
    /// `fa-solid fa-up-right-from-square`.
    pub const UP_RIGHT_FROM_SQUARE: Icon =
        Icon::new(Style::Solid, "up-right-from-square", '\u{f35d}', "\u{f35d}");
    /// `fa-solid fa-upload`.
    pub const UPLOAD: Icon = Icon::new(Style::Solid, "upload", '\u{f093}', "\u{f093}");
    /// `fa-solid fa-usd`.
    pub const USD: Icon = Icon::new(Style::Solid, "usd", '\u{24}', "\u{24}");
    /// `fa-solid fa-user`.
    pub const USER: Icon = Icon::new(Style::Solid, "user", '\u{f007}', "\u{f007}");
    /// `fa-solid fa-user-alt`.
    pub const USER_ALT: Icon = Icon::new(Style::Solid, "user-alt", '\u{f007}', "\u{f007}");
    /// `fa-solid fa-user-alt-slash`.
    pub const USER_ALT_SLASH: Icon =
        Icon::new(Style::Solid, "user-alt-slash", '\u{f506}', "\u{f506}");
    /// `fa-solid fa-user-astronaut`.
    pub const USER_ASTRONAUT: Icon =
        Icon::new(Style::Solid, "user-astronaut", '\u{f4fb}', "\u{f4fb}");
    /// `fa-solid fa-user-check`.
    pub const USER_CHECK: Icon = Icon::new(Style::Solid, "user-check", '\u{f4fc}', "\u{f4fc}");
    /// `fa-solid fa-user-circle`.
    pub const USER_CIRCLE: Icon = Icon::new(Style::Solid, "user-circle", '\u{f2bd}', "\u{f2bd}");
    /// `fa-solid fa-user-clock`.
    pub const USER_CLOCK: Icon = Icon::new(Style::Solid, "user-clock", '\u{f4fd}', "\u{f4fd}");
    /// `fa-solid fa-user-cog`.
    pub const USER_COG: Icon = Icon::new(Style::Solid, "user-cog", '\u{f4fe}', "\u{f4fe}");
    /// `fa-solid fa-user-doctor`.
    pub const USER_DOCTOR: Icon = Icon::new(Style::Solid, "user-doctor", '\u{f0f0}', "\u{f0f0}");
    /// `fa-solid fa-user-edit`.
    pub const USER_EDIT: Icon = Icon::new(Style::Solid, "user-edit", '\u{f4ff}', "\u{f4ff}");
    /// `fa-solid fa-user-friends`.
    pub const USER_FRIENDS: Icon = Icon::new(Style::Solid, "user-friends", '\u{f500}', "\u{f500}");
    /// `fa-solid fa-user-gear`.
    pub const USER_GEAR: Icon = Icon::new(Style::Solid, "user-gear", '\u{f4fe}', "\u{f4fe}");
    /// `fa-solid fa-user-graduate`.
    pub const USER_GRADUATE: Icon =
        Icon::new(Style::Solid, "user-graduate", '\u{f501}', "\u{f501}");
    /// `fa-solid fa-user-group`.
    pub const USER_GROUP: Icon = Icon::new(Style::Solid, "user-group", '\u{f500}', "\u{f500}");
    /// `fa-solid fa-user-injured`.
    pub const USER_INJURED: Icon = Icon::new(Style::Solid, "user-injured", '\u{f728}', "\u{f728}");
    /// `fa-solid fa-user-large`.
    pub const USER_LARGE: Icon = Icon::new(Style::Solid, "user-large", '\u{f007}', "\u{f007}");
    /// `fa-solid fa-user-large-slash`.
    pub const USER_LARGE_SLASH: Icon =
        Icon::new(Style::Solid, "user-large-slash", '\u{f506}', "\u{f506}");
    /// `fa-solid fa-user-lock`.
    pub const USER_LOCK: Icon = Icon::new(Style::Solid, "user-lock", '\u{f502}', "\u{f502}");
    /// `fa-solid fa-user-md`.
    pub const USER_MD: Icon = Icon::new(Style::Solid, "user-md", '\u{f0f0}', "\u{f0f0}");
    /// `fa-solid fa-user-minus`.
    pub const USER_MINUS: Icon = Icon::new(Style::Solid, "user-minus", '\u{f503}', "\u{f503}");
    /// `fa-solid fa-user-ninja`.
    pub const USER_NINJA: Icon = Icon::new(Style::Solid, "user-ninja", '\u{f504}', "\u{f504}");
    /// `fa-solid fa-user-nurse`.
    pub const USER_NURSE: Icon = Icon::new(Style::Solid, "user-nurse", '\u{f82f}', "\u{f82f}");
    /// `fa-solid fa-user-pen`.
    pub const USER_PEN: Icon = Icon::new(Style::Solid, "user-pen", '\u{f4ff}', "\u{f4ff}");
    /// `fa-solid fa-user-plus`.
    pub const USER_PLUS: Icon = Icon::new(Style::Solid, "user-plus", '\u{f234}', "\u{f234}");
    /// `fa-solid fa-user-secret`.
    pub const USER_SECRET: Icon = Icon::new(Style::Solid, "user-secret", '\u{f21b}', "\u{f21b}");
    /// `fa-solid fa-user-shield`.
    pub const USER_SHIELD: Icon = Icon::new(Style::Solid, "user-shield", '\u{f505}', "\u{f505}");
    /// `fa-solid fa-user-slash`.
    pub const USER_SLASH: Icon = Icon::new(Style::Solid, "user-slash", '\u{f506}', "\u{f506}");
    /// `fa-solid fa-user-tag`.
    pub const USER_TAG: Icon = Icon::new(Style::Solid, "user-tag", '\u{f507}', "\u{f507}");
    /// `fa-solid fa-user-tie`.
    pub const USER_TIE: Icon = Icon::new(Style::Solid, "user-tie", '\u{f508}', "\u{f508}");
    /// `fa-solid fa-user-times`.
    pub const USER_TIMES: Icon = Icon::new(Style::Solid, "user-times", '\u{f235}', "\u{f235}");
    /// `fa-solid fa-user-xmark`.
    pub const USER_XMARK: Icon = Icon::new(Style::Solid, "user-xmark", '\u{f235}', "\u{f235}");
    /// `fa-solid fa-users`.
    pub const USERS: Icon = Icon::new(Style::Solid, "users", '\u{f0c0}', "\u{f0c0}");
    /// `fa-solid fa-users-between-lines`.
    pub const USERS_BETWEEN_LINES: Icon =
        Icon::new(Style::Solid, "users-between-lines", '\u{e591}', "\u{e591}");
    /// `fa-solid fa-users-cog`.
    pub const USERS_COG: Icon = Icon::new(Style::Solid, "users-cog", '\u{f509}', "\u{f509}");
    /// `fa-solid fa-users-gear`.
    pub const USERS_GEAR: Icon = Icon::new(Style::Solid, "users-gear", '\u{f509}', "\u{f509}");
    /// `fa-solid fa-users-line`.
    pub const USERS_LINE: Icon = Icon::new(Style::Solid, "users-line", '\u{e592}', "\u{e592}");
    /// `fa-solid fa-users-rays`.
    pub const USERS_RAYS: Icon = Icon::new(Style::Solid, "users-rays", '\u{e593}', "\u{e593}");
    /// `fa-solid fa-users-rectangle`.
    pub const USERS_RECTANGLE: Icon =
        Icon::new(Style::Solid, "users-rectangle", '\u{e594}', "\u{e594}");
    /// `fa-solid fa-users-slash`.
    pub const USERS_SLASH: Icon = Icon::new(Style::Solid, "users-slash", '\u{e073}', "\u{e073}");
    /// `fa-solid fa-users-viewfinder`.
    pub const USERS_VIEWFINDER: Icon =
        Icon::new(Style::Solid, "users-viewfinder", '\u{e595}', "\u{e595}");
    /// `fa-solid fa-utensil-spoon`.
    pub const UTENSIL_SPOON: Icon =
        Icon::new(Style::Solid, "utensil-spoon", '\u{f2e5}', "\u{f2e5}");
    /// `fa-solid fa-utensils`.
    pub const UTENSILS: Icon = Icon::new(Style::Solid, "utensils", '\u{f2e7}', "\u{f2e7}");
    /// `fa-solid fa-v`.
    pub const V: Icon = Icon::new(Style::Solid, "v", '\u{56}', "\u{56}");
    /// `fa-solid fa-van-shuttle`.
    pub const VAN_SHUTTLE: Icon = Icon::new(Style::Solid, "van-shuttle", '\u{f5b6}', "\u{f5b6}");
    /// `fa-solid fa-vault`.
    pub const VAULT: Icon = Icon::new(Style::Solid, "vault", '\u{e2c5}', "\u{e2c5}");
    /// `fa-solid fa-vcard`.
    pub const VCARD: Icon = Icon::new(Style::Solid, "vcard", '\u{f2bb}', "\u{f2bb}");
    /// `fa-solid fa-vector-polygon`.
    pub const VECTOR_POLYGON: Icon =
        Icon::new(Style::Solid, "vector-polygon", '\u{f5ee}', "\u{f5ee}");
    /// `fa-solid fa-venus`.
    pub const VENUS: Icon = Icon::new(Style::Solid, "venus", '\u{f221}', "\u{f221}");
    /// `fa-solid fa-venus-double`.
    pub const VENUS_DOUBLE: Icon = Icon::new(Style::Solid, "venus-double", '\u{f226}', "\u{f226}");
    /// `fa-solid fa-venus-mars`.
    pub const VENUS_MARS: Icon = Icon::new(Style::Solid, "venus-mars", '\u{f228}', "\u{f228}");
    /// `fa-solid fa-vest`.
    pub const VEST: Icon = Icon::new(Style::Solid, "vest", '\u{e085}', "\u{e085}");
    /// `fa-solid fa-vest-patches`.
    pub const VEST_PATCHES: Icon = Icon::new(Style::Solid, "vest-patches", '\u{e086}', "\u{e086}");
    /// `fa-solid fa-vial`.
    pub const VIAL: Icon = Icon::new(Style::Solid, "vial", '\u{f492}', "\u{f492}");
    /// `fa-solid fa-vial-circle-check`.
    pub const VIAL_CIRCLE_CHECK: Icon =
        Icon::new(Style::Solid, "vial-circle-check", '\u{e596}', "\u{e596}");
    /// `fa-solid fa-vial-virus`.
    pub const VIAL_VIRUS: Icon = Icon::new(Style::Solid, "vial-virus", '\u{e597}', "\u{e597}");
    /// `fa-solid fa-vials`.
    pub const VIALS: Icon = Icon::new(Style::Solid, "vials", '\u{f493}', "\u{f493}");
    /// `fa-solid fa-video`.
    pub const VIDEO: Icon = Icon::new(Style::Solid, "video", '\u{f03d}', "\u{f03d}");
    /// `fa-solid fa-video-camera`.
    pub const VIDEO_CAMERA: Icon = Icon::new(Style::Solid, "video-camera", '\u{f03d}', "\u{f03d}");
    /// `fa-solid fa-video-slash`.
    pub const VIDEO_SLASH: Icon = Icon::new(Style::Solid, "video-slash", '\u{f4e2}', "\u{f4e2}");
    /// `fa-solid fa-vihara`.
    pub const VIHARA: Icon = Icon::new(Style::Solid, "vihara", '\u{f6a7}', "\u{f6a7}");
    /// `fa-solid fa-virgo`.
    pub const VIRGO: Icon = Icon::new(Style::Solid, "virgo", '\u{e850}', "\u{e850}");
    /// `fa-solid fa-virus`.
    pub const VIRUS: Icon = Icon::new(Style::Solid, "virus", '\u{e074}', "\u{e074}");
    /// `fa-solid fa-virus-covid`.
    pub const VIRUS_COVID: Icon = Icon::new(Style::Solid, "virus-covid", '\u{e4a8}', "\u{e4a8}");
    /// `fa-solid fa-virus-covid-slash`.
    pub const VIRUS_COVID_SLASH: Icon =
        Icon::new(Style::Solid, "virus-covid-slash", '\u{e4a9}', "\u{e4a9}");
    /// `fa-solid fa-virus-slash`.
    pub const VIRUS_SLASH: Icon = Icon::new(Style::Solid, "virus-slash", '\u{e075}', "\u{e075}");
    /// `fa-solid fa-viruses`.
    pub const VIRUSES: Icon = Icon::new(Style::Solid, "viruses", '\u{e076}', "\u{e076}");
    /// `fa-solid fa-voicemail`.
    pub const VOICEMAIL: Icon = Icon::new(Style::Solid, "voicemail", '\u{f897}', "\u{f897}");
    /// `fa-solid fa-volcano`.
    pub const VOLCANO: Icon = Icon::new(Style::Solid, "volcano", '\u{f770}', "\u{f770}");
    /// `fa-solid fa-volleyball`.
    pub const VOLLEYBALL: Icon = Icon::new(Style::Solid, "volleyball", '\u{f45f}', "\u{f45f}");
    /// `fa-solid fa-volleyball-ball`.
    pub const VOLLEYBALL_BALL: Icon =
        Icon::new(Style::Solid, "volleyball-ball", '\u{f45f}', "\u{f45f}");
    /// `fa-solid fa-volume`.
    pub const VOLUME: Icon = Icon::new(Style::Solid, "volume", '\u{f6a8}', "\u{f6a8}");
    /// `fa-solid fa-volume-control-phone`.
    pub const VOLUME_CONTROL_PHONE: Icon =
        Icon::new(Style::Solid, "volume-control-phone", '\u{f2a0}', "\u{f2a0}");
    /// `fa-solid fa-volume-down`.
    pub const VOLUME_DOWN: Icon = Icon::new(Style::Solid, "volume-down", '\u{f027}', "\u{f027}");
    /// `fa-solid fa-volume-high`.
    pub const VOLUME_HIGH: Icon = Icon::new(Style::Solid, "volume-high", '\u{f028}', "\u{f028}");
    /// `fa-solid fa-volume-low`.
    pub const VOLUME_LOW: Icon = Icon::new(Style::Solid, "volume-low", '\u{f027}', "\u{f027}");
    /// `fa-solid fa-volume-medium`.
    pub const VOLUME_MEDIUM: Icon =
        Icon::new(Style::Solid, "volume-medium", '\u{f6a8}', "\u{f6a8}");
    /// `fa-solid fa-volume-mute`.
    pub const VOLUME_MUTE: Icon = Icon::new(Style::Solid, "volume-mute", '\u{f6a9}', "\u{f6a9}");
    /// `fa-solid fa-volume-off`.
    pub const VOLUME_OFF: Icon = Icon::new(Style::Solid, "volume-off", '\u{f026}', "\u{f026}");
    /// `fa-solid fa-volume-times`.
    pub const VOLUME_TIMES: Icon = Icon::new(Style::Solid, "volume-times", '\u{f6a9}', "\u{f6a9}");
    /// `fa-solid fa-volume-up`.
    pub const VOLUME_UP: Icon = Icon::new(Style::Solid, "volume-up", '\u{f028}', "\u{f028}");
    /// `fa-solid fa-volume-xmark`.
    pub const VOLUME_XMARK: Icon = Icon::new(Style::Solid, "volume-xmark", '\u{f6a9}', "\u{f6a9}");
    /// `fa-solid fa-vote-yea`.
    pub const VOTE_YEA: Icon = Icon::new(Style::Solid, "vote-yea", '\u{f772}', "\u{f772}");
    /// `fa-solid fa-vr-cardboard`.
    pub const VR_CARDBOARD: Icon = Icon::new(Style::Solid, "vr-cardboard", '\u{f729}', "\u{f729}");
    /// `fa-solid fa-w`.
    pub const W: Icon = Icon::new(Style::Solid, "w", '\u{57}', "\u{57}");
    /// `fa-solid fa-walkie-talkie`.
    pub const WALKIE_TALKIE: Icon =
        Icon::new(Style::Solid, "walkie-talkie", '\u{f8ef}', "\u{f8ef}");
    /// `fa-solid fa-walking`.
    pub const WALKING: Icon = Icon::new(Style::Solid, "walking", '\u{f554}', "\u{f554}");
    /// `fa-solid fa-wallet`.
    pub const WALLET: Icon = Icon::new(Style::Solid, "wallet", '\u{f555}', "\u{f555}");
    /// `fa-solid fa-wand-magic`.
    pub const WAND_MAGIC: Icon = Icon::new(Style::Solid, "wand-magic", '\u{f0d0}', "\u{f0d0}");
    /// `fa-solid fa-wand-magic-sparkles`.
    pub const WAND_MAGIC_SPARKLES: Icon =
        Icon::new(Style::Solid, "wand-magic-sparkles", '\u{e2ca}', "\u{e2ca}");
    /// `fa-solid fa-wand-sparkles`.
    pub const WAND_SPARKLES: Icon =
        Icon::new(Style::Solid, "wand-sparkles", '\u{f72b}', "\u{f72b}");
    /// `fa-solid fa-warehouse`.
    pub const WAREHOUSE: Icon = Icon::new(Style::Solid, "warehouse", '\u{f494}', "\u{f494}");
    /// `fa-solid fa-warning`.
    pub const WARNING: Icon = Icon::new(Style::Solid, "warning", '\u{f071}', "\u{f071}");
    /// `fa-solid fa-water`.
    pub const WATER: Icon = Icon::new(Style::Solid, "water", '\u{f773}', "\u{f773}");
    /// `fa-solid fa-water-ladder`.
    pub const WATER_LADDER: Icon = Icon::new(Style::Solid, "water-ladder", '\u{f5c5}', "\u{f5c5}");
    /// `fa-solid fa-wave-square`.
    pub const WAVE_SQUARE: Icon = Icon::new(Style::Solid, "wave-square", '\u{f83e}', "\u{f83e}");
    /// `fa-solid fa-web-awesome`.
    pub const WEB_AWESOME: Icon = Icon::new(Style::Solid, "web-awesome", '\u{e682}', "\u{e682}");
    /// `fa-solid fa-weight`.
    pub const WEIGHT: Icon = Icon::new(Style::Solid, "weight", '\u{f496}', "\u{f496}");
    /// `fa-solid fa-weight-hanging`.
    pub const WEIGHT_HANGING: Icon =
        Icon::new(Style::Solid, "weight-hanging", '\u{f5cd}', "\u{f5cd}");
    /// `fa-solid fa-weight-scale`.
    pub const WEIGHT_SCALE: Icon = Icon::new(Style::Solid, "weight-scale", '\u{f496}', "\u{f496}");
    /// `fa-solid fa-wheat-alt`.
    pub const WHEAT_ALT: Icon = Icon::new(Style::Solid, "wheat-alt", '\u{e2cd}', "\u{e2cd}");
    /// `fa-solid fa-wheat-awn`.
    pub const WHEAT_AWN: Icon = Icon::new(Style::Solid, "wheat-awn", '\u{e2cd}', "\u{e2cd}");
    /// `fa-solid fa-wheat-awn-circle-exclamation`.
    pub const WHEAT_AWN_CIRCLE_EXCLAMATION: Icon = Icon::new(
        Style::Solid,
        "wheat-awn-circle-exclamation",
        '\u{e598}',
        "\u{e598}",
    );
    /// `fa-solid fa-wheelchair`.
    pub const WHEELCHAIR: Icon = Icon::new(Style::Solid, "wheelchair", '\u{f193}', "\u{f193}");
    /// `fa-solid fa-wheelchair-alt`.
    pub const WHEELCHAIR_ALT: Icon =
        Icon::new(Style::Solid, "wheelchair-alt", '\u{e2ce}', "\u{e2ce}");
    /// `fa-solid fa-wheelchair-move`.
    pub const WHEELCHAIR_MOVE: Icon =
        Icon::new(Style::Solid, "wheelchair-move", '\u{e2ce}', "\u{e2ce}");
    /// `fa-solid fa-whiskey-glass`.
    pub const WHISKEY_GLASS: Icon =
        Icon::new(Style::Solid, "whiskey-glass", '\u{f7a0}', "\u{f7a0}");
    /// `fa-solid fa-wifi`.
    pub const WIFI: Icon = Icon::new(Style::Solid, "wifi", '\u{f1eb}', "\u{f1eb}");
    /// `fa-solid fa-wifi-3`.
    pub const WIFI_3: Icon = Icon::new(Style::Solid, "wifi-3", '\u{f1eb}', "\u{f1eb}");
    /// `fa-solid fa-wifi-strong`.
    pub const WIFI_STRONG: Icon = Icon::new(Style::Solid, "wifi-strong", '\u{f1eb}', "\u{f1eb}");
    /// `fa-solid fa-wind`.
    pub const WIND: Icon = Icon::new(Style::Solid, "wind", '\u{f72e}', "\u{f72e}");
    /// `fa-solid fa-window-close`.
    pub const WINDOW_CLOSE: Icon = Icon::new(Style::Solid, "window-close", '\u{f410}', "\u{f410}");
    /// `fa-solid fa-window-maximize`.
    pub const WINDOW_MAXIMIZE: Icon =
        Icon::new(Style::Solid, "window-maximize", '\u{f2d0}', "\u{f2d0}");
    /// `fa-solid fa-window-minimize`.
    pub const WINDOW_MINIMIZE: Icon =
        Icon::new(Style::Solid, "window-minimize", '\u{f2d1}', "\u{f2d1}");
    /// `fa-solid fa-window-restore`.
    pub const WINDOW_RESTORE: Icon =
        Icon::new(Style::Solid, "window-restore", '\u{f2d2}', "\u{f2d2}");
    /// `fa-solid fa-wine-bottle`.
    pub const WINE_BOTTLE: Icon = Icon::new(Style::Solid, "wine-bottle", '\u{f72f}', "\u{f72f}");
    /// `fa-solid fa-wine-glass`.
    pub const WINE_GLASS: Icon = Icon::new(Style::Solid, "wine-glass", '\u{f4e3}', "\u{f4e3}");
    /// `fa-solid fa-wine-glass-alt`.
    pub const WINE_GLASS_ALT: Icon =
        Icon::new(Style::Solid, "wine-glass-alt", '\u{f5ce}', "\u{f5ce}");
    /// `fa-solid fa-wine-glass-empty`.
    pub const WINE_GLASS_EMPTY: Icon =
        Icon::new(Style::Solid, "wine-glass-empty", '\u{f5ce}', "\u{f5ce}");
    /// `fa-solid fa-won`.
    pub const WON: Icon = Icon::new(Style::Solid, "won", '\u{f159}', "\u{f159}");
    /// `fa-solid fa-won-sign`.
    pub const WON_SIGN: Icon = Icon::new(Style::Solid, "won-sign", '\u{f159}', "\u{f159}");
    /// `fa-solid fa-worm`.
    pub const WORM: Icon = Icon::new(Style::Solid, "worm", '\u{e599}', "\u{e599}");
    /// `fa-solid fa-wrench`.
    pub const WRENCH: Icon = Icon::new(Style::Solid, "wrench", '\u{f0ad}', "\u{f0ad}");
    /// `fa-solid fa-x`.
    pub const X: Icon = Icon::new(Style::Solid, "x", '\u{58}', "\u{58}");
    /// `fa-solid fa-x-ray`.
    pub const X_RAY: Icon = Icon::new(Style::Solid, "x-ray", '\u{f497}', "\u{f497}");
    /// `fa-solid fa-xmark`.
    pub const XMARK: Icon = Icon::new(Style::Solid, "xmark", '\u{f00d}', "\u{f00d}");
    /// `fa-solid fa-xmark-circle`.
    pub const XMARK_CIRCLE: Icon = Icon::new(Style::Solid, "xmark-circle", '\u{f057}', "\u{f057}");
    /// `fa-solid fa-xmark-square`.
    pub const XMARK_SQUARE: Icon = Icon::new(Style::Solid, "xmark-square", '\u{f2d3}', "\u{f2d3}");
    /// `fa-solid fa-xmarks-lines`.
    pub const XMARKS_LINES: Icon = Icon::new(Style::Solid, "xmarks-lines", '\u{e59a}', "\u{e59a}");
    /// `fa-solid fa-y`.
    pub const Y: Icon = Icon::new(Style::Solid, "y", '\u{59}', "\u{59}");
    /// `fa-solid fa-yen`.
    pub const YEN: Icon = Icon::new(Style::Solid, "yen", '\u{f157}', "\u{f157}");
    /// `fa-solid fa-yen-sign`.
    pub const YEN_SIGN: Icon = Icon::new(Style::Solid, "yen-sign", '\u{f157}', "\u{f157}");
    /// `fa-solid fa-yin-yang`.
    pub const YIN_YANG: Icon = Icon::new(Style::Solid, "yin-yang", '\u{f6ad}', "\u{f6ad}");
    /// `fa-solid fa-z`.
    pub const Z: Icon = Icon::new(Style::Solid, "z", '\u{5a}', "\u{5a}");
    /// `fa-solid fa-zap`.
    pub const ZAP: Icon = Icon::new(Style::Solid, "zap", '\u{f0e7}', "\u{f0e7}");

    /// Todos os ícones `fa-solid`, em ordem alfabética do nome.
    pub static ALL: [Icon; 2001] = [
        _0,
        _1,
        _2,
        _3,
        _4,
        _5,
        _6,
        _7,
        _8,
        _9,
        A,
        AD,
        ADD,
        ADDRESS_BOOK,
        ADDRESS_CARD,
        ADJUST,
        AIR_FRESHENER,
        ALARM_CLOCK,
        ALIGN_CENTER,
        ALIGN_JUSTIFY,
        ALIGN_LEFT,
        ALIGN_RIGHT,
        ALLERGIES,
        AMBULANCE,
        AMERICAN_SIGN_LANGUAGE_INTERPRETING,
        ANCHOR,
        ANCHOR_CIRCLE_CHECK,
        ANCHOR_CIRCLE_EXCLAMATION,
        ANCHOR_CIRCLE_XMARK,
        ANCHOR_LOCK,
        ANGLE_DOUBLE_DOWN,
        ANGLE_DOUBLE_LEFT,
        ANGLE_DOUBLE_RIGHT,
        ANGLE_DOUBLE_UP,
        ANGLE_DOWN,
        ANGLE_LEFT,
        ANGLE_RIGHT,
        ANGLE_UP,
        ANGLES_DOWN,
        ANGLES_LEFT,
        ANGLES_RIGHT,
        ANGLES_UP,
        ANGRY,
        ANKH,
        APPLE_ALT,
        APPLE_WHOLE,
        AQUARIUS,
        ARCHIVE,
        ARCHWAY,
        AREA_CHART,
        ARIES,
        ARROW_ALT_CIRCLE_DOWN,
        ARROW_ALT_CIRCLE_LEFT,
        ARROW_ALT_CIRCLE_RIGHT,
        ARROW_ALT_CIRCLE_UP,
        ARROW_CIRCLE_DOWN,
        ARROW_CIRCLE_LEFT,
        ARROW_CIRCLE_RIGHT,
        ARROW_CIRCLE_UP,
        ARROW_DOWN,
        ARROW_DOWN_1_9,
        ARROW_DOWN_9_1,
        ARROW_DOWN_A_Z,
        ARROW_DOWN_LONG,
        ARROW_DOWN_SHORT_WIDE,
        ARROW_DOWN_UP_ACROSS_LINE,
        ARROW_DOWN_UP_LOCK,
        ARROW_DOWN_WIDE_SHORT,
        ARROW_DOWN_Z_A,
        ARROW_LEFT,
        ARROW_LEFT_LONG,
        ARROW_LEFT_ROTATE,
        ARROW_POINTER,
        ARROW_RIGHT,
        ARROW_RIGHT_ARROW_LEFT,
        ARROW_RIGHT_FROM_BRACKET,
        ARROW_RIGHT_FROM_FILE,
        ARROW_RIGHT_LONG,
        ARROW_RIGHT_ROTATE,
        ARROW_RIGHT_TO_BRACKET,
        ARROW_RIGHT_TO_CITY,
        ARROW_RIGHT_TO_FILE,
        ARROW_ROTATE_BACK,
        ARROW_ROTATE_BACKWARD,
        ARROW_ROTATE_FORWARD,
        ARROW_ROTATE_LEFT,
        ARROW_ROTATE_RIGHT,
        ARROW_TREND_DOWN,
        ARROW_TREND_UP,
        ARROW_TURN_DOWN,
        ARROW_TURN_UP,
        ARROW_UP,
        ARROW_UP_1_9,
        ARROW_UP_9_1,
        ARROW_UP_A_Z,
        ARROW_UP_FROM_BRACKET,
        ARROW_UP_FROM_GROUND_WATER,
        ARROW_UP_FROM_WATER_PUMP,
        ARROW_UP_LONG,
        ARROW_UP_RIGHT_DOTS,
        ARROW_UP_RIGHT_FROM_SQUARE,
        ARROW_UP_SHORT_WIDE,
        ARROW_UP_WIDE_SHORT,
        ARROW_UP_Z_A,
        ARROWS,
        ARROWS_ALT,
        ARROWS_ALT_H,
        ARROWS_ALT_V,
        ARROWS_DOWN_TO_LINE,
        ARROWS_DOWN_TO_PEOPLE,
        ARROWS_H,
        ARROWS_LEFT_RIGHT,
        ARROWS_LEFT_RIGHT_TO_LINE,
        ARROWS_ROTATE,
        ARROWS_SPIN,
        ARROWS_SPLIT_UP_AND_LEFT,
        ARROWS_TO_CIRCLE,
        ARROWS_TO_DOT,
        ARROWS_TO_EYE,
        ARROWS_TURN_RIGHT,
        ARROWS_TURN_TO_DOTS,
        ARROWS_UP_DOWN,
        ARROWS_UP_DOWN_LEFT_RIGHT,
        ARROWS_UP_TO_LINE,
        ARROWS_V,
        ASL_INTERPRETING,
        ASSISTIVE_LISTENING_SYSTEMS,
        ASTERISK,
        AT,
        ATLAS,
        ATOM,
        AUDIO_DESCRIPTION,
        AUSTRAL_SIGN,
        AUTOMOBILE,
        AWARD,
        B,
        BABY,
        BABY_CARRIAGE,
        BACKSPACE,
        BACKWARD,
        BACKWARD_FAST,
        BACKWARD_STEP,
        BACON,
        BACTERIA,
        BACTERIUM,
        BAG_SHOPPING,
        BAHAI,
        BAHT_SIGN,
        BALANCE_SCALE,
        BALANCE_SCALE_LEFT,
        BALANCE_SCALE_RIGHT,
        BAN,
        BAN_SMOKING,
        BAND_AID,
        BANDAGE,
        BANGLADESHI_TAKA_SIGN,
        BANK,
        BAR_CHART,
        BARCODE,
        BARS,
        BARS_PROGRESS,
        BARS_STAGGERED,
        BASEBALL,
        BASEBALL_BALL,
        BASEBALL_BAT_BALL,
        BASKET_SHOPPING,
        BASKETBALL,
        BASKETBALL_BALL,
        BATH,
        BATHTUB,
        BATTERY,
        BATTERY_0,
        BATTERY_2,
        BATTERY_3,
        BATTERY_4,
        BATTERY_5,
        BATTERY_CAR,
        BATTERY_EMPTY,
        BATTERY_FULL,
        BATTERY_HALF,
        BATTERY_QUARTER,
        BATTERY_THREE_QUARTERS,
        BED,
        BED_PULSE,
        BEER,
        BEER_MUG_EMPTY,
        BELL,
        BELL_CONCIERGE,
        BELL_SLASH,
        BEZIER_CURVE,
        BIBLE,
        BICYCLE,
        BIKING,
        BINOCULARS,
        BIOHAZARD,
        BIRTHDAY_CAKE,
        BITCOIN_SIGN,
        BLACKBOARD,
        BLENDER,
        BLENDER_PHONE,
        BLIND,
        BLOG,
        BOLD,
        BOLT,
        BOLT_LIGHTNING,
        BOMB,
        BONE,
        BONG,
        BOOK,
        BOOK_ATLAS,
        BOOK_BIBLE,
        BOOK_BOOKMARK,
        BOOK_DEAD,
        BOOK_JOURNAL_WHILLS,
        BOOK_MEDICAL,
        BOOK_OPEN,
        BOOK_OPEN_READER,
        BOOK_QURAN,
        BOOK_READER,
        BOOK_SKULL,
        BOOK_TANAKH,
        BOOKMARK,
        BORDER_ALL,
        BORDER_NONE,
        BORDER_STYLE,
        BORDER_TOP_LEFT,
        BORE_HOLE,
        BOTTLE_DROPLET,
        BOTTLE_WATER,
        BOWL_FOOD,
        BOWL_RICE,
        BOWLING_BALL,
        BOX,
        BOX_ARCHIVE,
        BOX_OPEN,
        BOX_TISSUE,
        BOXES,
        BOXES_ALT,
        BOXES_PACKING,
        BOXES_STACKED,
        BRAILLE,
        BRAIN,
        BRAZILIAN_REAL_SIGN,
        BREAD_SLICE,
        BRIDGE,
        BRIDGE_CIRCLE_CHECK,
        BRIDGE_CIRCLE_EXCLAMATION,
        BRIDGE_CIRCLE_XMARK,
        BRIDGE_LOCK,
        BRIDGE_WATER,
        BRIEFCASE,
        BRIEFCASE_CLOCK,
        BRIEFCASE_MEDICAL,
        BROADCAST_TOWER,
        BROOM,
        BROOM_BALL,
        BRUSH,
        BUCKET,
        BUG,
        BUG_SLASH,
        BUGS,
        BUILDING,
        BUILDING_CIRCLE_ARROW_RIGHT,
        BUILDING_CIRCLE_CHECK,
        BUILDING_CIRCLE_EXCLAMATION,
        BUILDING_CIRCLE_XMARK,
        BUILDING_COLUMNS,
        BUILDING_FLAG,
        BUILDING_LOCK,
        BUILDING_NGO,
        BUILDING_SHIELD,
        BUILDING_UN,
        BUILDING_USER,
        BUILDING_WHEAT,
        BULLHORN,
        BULLSEYE,
        BURGER,
        BURN,
        BURST,
        BUS,
        BUS_ALT,
        BUS_SIDE,
        BUS_SIMPLE,
        BUSINESS_TIME,
        C,
        CAB,
        CABLE_CAR,
        CAKE,
        CAKE_CANDLES,
        CALCULATOR,
        CALENDAR,
        CALENDAR_ALT,
        CALENDAR_CHECK,
        CALENDAR_DAY,
        CALENDAR_DAYS,
        CALENDAR_MINUS,
        CALENDAR_PLUS,
        CALENDAR_TIMES,
        CALENDAR_WEEK,
        CALENDAR_XMARK,
        CAMERA,
        CAMERA_ALT,
        CAMERA_RETRO,
        CAMERA_ROTATE,
        CAMPGROUND,
        CANCEL,
        CANCER,
        CANDY_CANE,
        CANNABIS,
        CAPRICORN,
        CAPSULES,
        CAR,
        CAR_ALT,
        CAR_BATTERY,
        CAR_BURST,
        CAR_CRASH,
        CAR_ON,
        CAR_REAR,
        CAR_SIDE,
        CAR_TUNNEL,
        CARAVAN,
        CARET_DOWN,
        CARET_LEFT,
        CARET_RIGHT,
        CARET_SQUARE_DOWN,
        CARET_SQUARE_LEFT,
        CARET_SQUARE_RIGHT,
        CARET_SQUARE_UP,
        CARET_UP,
        CARRIAGE_BABY,
        CARROT,
        CART_ARROW_DOWN,
        CART_FLATBED,
        CART_FLATBED_SUITCASE,
        CART_PLUS,
        CART_SHOPPING,
        CASH_REGISTER,
        CAT,
        CEDI_SIGN,
        CENT_SIGN,
        CERTIFICATE,
        CHAIN,
        CHAIN_BROKEN,
        CHAIN_SLASH,
        CHAIR,
        CHALKBOARD,
        CHALKBOARD_TEACHER,
        CHALKBOARD_USER,
        CHAMPAGNE_GLASSES,
        CHARGING_STATION,
        CHART_AREA,
        CHART_BAR,
        CHART_COLUMN,
        CHART_DIAGRAM,
        CHART_GANTT,
        CHART_LINE,
        CHART_PIE,
        CHART_SIMPLE,
        CHECK,
        CHECK_CIRCLE,
        CHECK_DOUBLE,
        CHECK_SQUARE,
        CHECK_TO_SLOT,
        CHEESE,
        CHESS,
        CHESS_BISHOP,
        CHESS_BOARD,
        CHESS_KING,
        CHESS_KNIGHT,
        CHESS_PAWN,
        CHESS_QUEEN,
        CHESS_ROOK,
        CHEVRON_CIRCLE_DOWN,
        CHEVRON_CIRCLE_LEFT,
        CHEVRON_CIRCLE_RIGHT,
        CHEVRON_CIRCLE_UP,
        CHEVRON_DOWN,
        CHEVRON_LEFT,
        CHEVRON_RIGHT,
        CHEVRON_UP,
        CHILD,
        CHILD_COMBATANT,
        CHILD_DRESS,
        CHILD_REACHING,
        CHILD_RIFLE,
        CHILDREN,
        CHURCH,
        CIRCLE,
        CIRCLE_ARROW_DOWN,
        CIRCLE_ARROW_LEFT,
        CIRCLE_ARROW_RIGHT,
        CIRCLE_ARROW_UP,
        CIRCLE_CHECK,
        CIRCLE_CHEVRON_DOWN,
        CIRCLE_CHEVRON_LEFT,
        CIRCLE_CHEVRON_RIGHT,
        CIRCLE_CHEVRON_UP,
        CIRCLE_DOLLAR_TO_SLOT,
        CIRCLE_DOT,
        CIRCLE_DOWN,
        CIRCLE_EXCLAMATION,
        CIRCLE_H,
        CIRCLE_HALF_STROKE,
        CIRCLE_INFO,
        CIRCLE_LEFT,
        CIRCLE_MINUS,
        CIRCLE_NODES,
        CIRCLE_NOTCH,
        CIRCLE_PAUSE,
        CIRCLE_PLAY,
        CIRCLE_PLUS,
        CIRCLE_QUESTION,
        CIRCLE_RADIATION,
        CIRCLE_RIGHT,
        CIRCLE_STOP,
        CIRCLE_UP,
        CIRCLE_USER,
        CIRCLE_XMARK,
        CITY,
        CLAPPERBOARD,
        CLINIC_MEDICAL,
        CLIPBOARD,
        CLIPBOARD_CHECK,
        CLIPBOARD_LIST,
        CLIPBOARD_QUESTION,
        CLIPBOARD_USER,
        CLOCK,
        CLOCK_FOUR,
        CLOCK_ROTATE_LEFT,
        CLONE,
        CLOSE,
        CLOSED_CAPTIONING,
        CLOSED_CAPTIONING_SLASH,
        CLOUD,
        CLOUD_ARROW_DOWN,
        CLOUD_ARROW_UP,
        CLOUD_BOLT,
        CLOUD_DOWNLOAD,
        CLOUD_DOWNLOAD_ALT,
        CLOUD_MEATBALL,
        CLOUD_MOON,
        CLOUD_MOON_RAIN,
        CLOUD_RAIN,
        CLOUD_SHOWERS_HEAVY,
        CLOUD_SHOWERS_WATER,
        CLOUD_SUN,
        CLOUD_SUN_RAIN,
        CLOUD_UPLOAD,
        CLOUD_UPLOAD_ALT,
        CLOVER,
        CNY,
        COCKTAIL,
        CODE,
        CODE_BRANCH,
        CODE_COMMIT,
        CODE_COMPARE,
        CODE_FORK,
        CODE_MERGE,
        CODE_PULL_REQUEST,
        COFFEE,
        COG,
        COGS,
        COINS,
        COLON_SIGN,
        COLUMNS,
        COMMENT,
        COMMENT_ALT,
        COMMENT_DOLLAR,
        COMMENT_DOTS,
        COMMENT_MEDICAL,
        COMMENT_NODES,
        COMMENT_SLASH,
        COMMENT_SMS,
        COMMENTING,
        COMMENTS,
        COMMENTS_DOLLAR,
        COMPACT_DISC,
        COMPASS,
        COMPASS_DRAFTING,
        COMPRESS,
        COMPRESS_ALT,
        COMPRESS_ARROWS_ALT,
        COMPUTER,
        COMPUTER_MOUSE,
        CONCIERGE_BELL,
        CONTACT_BOOK,
        CONTACT_CARD,
        COOKIE,
        COOKIE_BITE,
        COPY,
        COPYRIGHT,
        COUCH,
        COW,
        CREDIT_CARD,
        CREDIT_CARD_ALT,
        CROP,
        CROP_ALT,
        CROP_SIMPLE,
        CROSS,
        CROSSHAIRS,
        CROW,
        CROWN,
        CRUTCH,
        CRUZEIRO_SIGN,
        CUBE,
        CUBES,
        CUBES_STACKED,
        CUT,
        CUTLERY,
        D,
        DASHBOARD,
        DATABASE,
        DEAF,
        DEAFNESS,
        DEDENT,
        DELETE_LEFT,
        DEMOCRAT,
        DESKTOP,
        DESKTOP_ALT,
        DHARMACHAKRA,
        DIAGNOSES,
        DIAGRAM_NEXT,
        DIAGRAM_PREDECESSOR,
        DIAGRAM_PROJECT,
        DIAGRAM_SUCCESSOR,
        DIAMOND,
        DIAMOND_TURN_RIGHT,
        DICE,
        DICE_D20,
        DICE_D6,
        DICE_FIVE,
        DICE_FOUR,
        DICE_ONE,
        DICE_SIX,
        DICE_THREE,
        DICE_TWO,
        DIGGING,
        DIGITAL_TACHOGRAPH,
        DIRECTIONS,
        DISEASE,
        DISPLAY,
        DIVIDE,
        DIZZY,
        DNA,
        DOG,
        DOLLAR,
        DOLLAR_SIGN,
        DOLLY,
        DOLLY_BOX,
        DOLLY_FLATBED,
        DONATE,
        DONG_SIGN,
        DOOR_CLOSED,
        DOOR_OPEN,
        DOT_CIRCLE,
        DOVE,
        DOWN_LEFT_AND_UP_RIGHT_TO_CENTER,
        DOWN_LONG,
        DOWNLOAD,
        DRAFTING_COMPASS,
        DRAGON,
        DRAW_POLYGON,
        DRIVERS_LICENSE,
        DROPLET,
        DROPLET_SLASH,
        DRUM,
        DRUM_STEELPAN,
        DRUMSTICK_BITE,
        DUMBBELL,
        DUMPSTER,
        DUMPSTER_FIRE,
        DUNGEON,
        E,
        EAR_DEAF,
        EAR_LISTEN,
        EARTH,
        EARTH_AFRICA,
        EARTH_AMERICA,
        EARTH_AMERICAS,
        EARTH_ASIA,
        EARTH_EUROPE,
        EARTH_OCEANIA,
        EDIT,
        EGG,
        EJECT,
        ELEVATOR,
        ELLIPSIS,
        ELLIPSIS_H,
        ELLIPSIS_V,
        ELLIPSIS_VERTICAL,
        ENVELOPE,
        ENVELOPE_CIRCLE_CHECK,
        ENVELOPE_OPEN,
        ENVELOPE_OPEN_TEXT,
        ENVELOPE_SQUARE,
        ENVELOPES_BULK,
        EQUALS,
        ERASER,
        ETHERNET,
        EUR,
        EURO,
        EURO_SIGN,
        EXCHANGE,
        EXCHANGE_ALT,
        EXCLAMATION,
        EXCLAMATION_CIRCLE,
        EXCLAMATION_TRIANGLE,
        EXPAND,
        EXPAND_ALT,
        EXPAND_ARROWS_ALT,
        EXPLOSION,
        EXTERNAL_LINK,
        EXTERNAL_LINK_ALT,
        EXTERNAL_LINK_SQUARE,
        EXTERNAL_LINK_SQUARE_ALT,
        EYE,
        EYE_DROPPER,
        EYE_DROPPER_EMPTY,
        EYE_LOW_VISION,
        EYE_SLASH,
        EYEDROPPER,
        F,
        FACE_ANGRY,
        FACE_DIZZY,
        FACE_FLUSHED,
        FACE_FROWN,
        FACE_FROWN_OPEN,
        FACE_GRIMACE,
        FACE_GRIN,
        FACE_GRIN_BEAM,
        FACE_GRIN_BEAM_SWEAT,
        FACE_GRIN_HEARTS,
        FACE_GRIN_SQUINT,
        FACE_GRIN_SQUINT_TEARS,
        FACE_GRIN_STARS,
        FACE_GRIN_TEARS,
        FACE_GRIN_TONGUE,
        FACE_GRIN_TONGUE_SQUINT,
        FACE_GRIN_TONGUE_WINK,
        FACE_GRIN_WIDE,
        FACE_GRIN_WINK,
        FACE_KISS,
        FACE_KISS_BEAM,
        FACE_KISS_WINK_HEART,
        FACE_LAUGH,
        FACE_LAUGH_BEAM,
        FACE_LAUGH_SQUINT,
        FACE_LAUGH_WINK,
        FACE_MEH,
        FACE_MEH_BLANK,
        FACE_ROLLING_EYES,
        FACE_SAD_CRY,
        FACE_SAD_TEAR,
        FACE_SMILE,
        FACE_SMILE_BEAM,
        FACE_SMILE_WINK,
        FACE_SURPRISE,
        FACE_TIRED,
        FAN,
        FAST_BACKWARD,
        FAST_FORWARD,
        FAUCET,
        FAUCET_DRIP,
        FAX,
        FEATHER,
        FEATHER_ALT,
        FEATHER_POINTED,
        FEED,
        FEMALE,
        FERRY,
        FIGHTER_JET,
        FILE,
        FILE_ALT,
        FILE_ARCHIVE,
        FILE_ARROW_DOWN,
        FILE_ARROW_UP,
        FILE_AUDIO,
        FILE_CIRCLE_CHECK,
        FILE_CIRCLE_EXCLAMATION,
        FILE_CIRCLE_MINUS,
        FILE_CIRCLE_PLUS,
        FILE_CIRCLE_QUESTION,
        FILE_CIRCLE_XMARK,
        FILE_CLIPBOARD,
        FILE_CODE,
        FILE_CONTRACT,
        FILE_CSV,
        FILE_DOWNLOAD,
        FILE_EDIT,
        FILE_EXCEL,
        FILE_EXPORT,
        FILE_FRAGMENT,
        FILE_HALF_DASHED,
        FILE_IMAGE,
        FILE_IMPORT,
        FILE_INVOICE,
        FILE_INVOICE_DOLLAR,
        FILE_LINES,
        FILE_MEDICAL,
        FILE_MEDICAL_ALT,
        FILE_PDF,
        FILE_PEN,
        FILE_POWERPOINT,
        FILE_PRESCRIPTION,
        FILE_SHIELD,
        FILE_SIGNATURE,
        FILE_TEXT,
        FILE_UPLOAD,
        FILE_VIDEO,
        FILE_WAVEFORM,
        FILE_WORD,
        FILE_ZIPPER,
        FILL,
        FILL_DRIP,
        FILM,
        FILM_ALT,
        FILM_SIMPLE,
        FILTER,
        FILTER_CIRCLE_DOLLAR,
        FILTER_CIRCLE_XMARK,
        FINGERPRINT,
        FIRE,
        FIRE_ALT,
        FIRE_BURNER,
        FIRE_EXTINGUISHER,
        FIRE_FLAME_CURVED,
        FIRE_FLAME_SIMPLE,
        FIRST_AID,
        FISH,
        FISH_FINS,
        FIST_RAISED,
        FLAG,
        FLAG_CHECKERED,
        FLAG_USA,
        FLASK,
        FLASK_VIAL,
        FLOPPY_DISK,
        FLORIN_SIGN,
        FLUSHED,
        FOLDER,
        FOLDER_BLANK,
        FOLDER_CLOSED,
        FOLDER_MINUS,
        FOLDER_OPEN,
        FOLDER_PLUS,
        FOLDER_TREE,
        FONT,
        FONT_AWESOME,
        FONT_AWESOME_FLAG,
        FONT_AWESOME_LOGO_FULL,
        FOOTBALL,
        FOOTBALL_BALL,
        FORWARD,
        FORWARD_FAST,
        FORWARD_STEP,
        FRANC_SIGN,
        FROG,
        FROWN,
        FROWN_OPEN,
        FUNNEL_DOLLAR,
        FUTBOL,
        FUTBOL_BALL,
        G,
        GAMEPAD,
        GAS_PUMP,
        GAUGE,
        GAUGE_HIGH,
        GAUGE_MED,
        GAUGE_SIMPLE,
        GAUGE_SIMPLE_HIGH,
        GAUGE_SIMPLE_MED,
        GAVEL,
        GBP,
        GEAR,
        GEARS,
        GEM,
        GEMINI,
        GENDERLESS,
        GHOST,
        GIFT,
        GIFTS,
        GLASS_CHEERS,
        GLASS_MARTINI,
        GLASS_MARTINI_ALT,
        GLASS_WATER,
        GLASS_WATER_DROPLET,
        GLASS_WHISKEY,
        GLASSES,
        GLOBE,
        GLOBE_AFRICA,
        GLOBE_AMERICAS,
        GLOBE_ASIA,
        GLOBE_EUROPE,
        GLOBE_OCEANIA,
        GOLF_BALL,
        GOLF_BALL_TEE,
        GOPURAM,
        GRADUATION_CAP,
        GREATER_THAN,
        GREATER_THAN_EQUAL,
        GRID_HORIZONTAL,
        GRID_VERTICAL,
        GRIMACE,
        GRIN,
        GRIN_ALT,
        GRIN_BEAM,
        GRIN_BEAM_SWEAT,
        GRIN_HEARTS,
        GRIN_SQUINT,
        GRIN_SQUINT_TEARS,
        GRIN_STARS,
        GRIN_TEARS,
        GRIN_TONGUE,
        GRIN_TONGUE_SQUINT,
        GRIN_TONGUE_WINK,
        GRIN_WINK,
        GRIP,
        GRIP_HORIZONTAL,
        GRIP_LINES,
        GRIP_LINES_VERTICAL,
        GRIP_VERTICAL,
        GROUP_ARROWS_ROTATE,
        GUARANI_SIGN,
        GUITAR,
        GUN,
        H,
        H_SQUARE,
        HAMBURGER,
        HAMMER,
        HAMSA,
        HAND,
        HAND_BACK_FIST,
        HAND_DOTS,
        HAND_FIST,
        HAND_HOLDING,
        HAND_HOLDING_DOLLAR,
        HAND_HOLDING_DROPLET,
        HAND_HOLDING_HAND,
        HAND_HOLDING_HEART,
        HAND_HOLDING_MEDICAL,
        HAND_HOLDING_USD,
        HAND_HOLDING_WATER,
        HAND_LIZARD,
        HAND_MIDDLE_FINGER,
        HAND_PAPER,
        HAND_PEACE,
        HAND_POINT_DOWN,
        HAND_POINT_LEFT,
        HAND_POINT_RIGHT,
        HAND_POINT_UP,
        HAND_POINTER,
        HAND_ROCK,
        HAND_SCISSORS,
        HAND_SPARKLES,
        HAND_SPOCK,
        HANDCUFFS,
        HANDS,
        HANDS_AMERICAN_SIGN_LANGUAGE_INTERPRETING,
        HANDS_ASL_INTERPRETING,
        HANDS_BOUND,
        HANDS_BUBBLES,
        HANDS_CLAPPING,
        HANDS_HELPING,
        HANDS_HOLDING,
        HANDS_HOLDING_CHILD,
        HANDS_HOLDING_CIRCLE,
        HANDS_PRAYING,
        HANDS_WASH,
        HANDSHAKE,
        HANDSHAKE_ALT,
        HANDSHAKE_ALT_SLASH,
        HANDSHAKE_ANGLE,
        HANDSHAKE_SIMPLE,
        HANDSHAKE_SIMPLE_SLASH,
        HANDSHAKE_SLASH,
        HANUKIAH,
        HARD_DRIVE,
        HARD_HAT,
        HARD_OF_HEARING,
        HASHTAG,
        HAT_COWBOY,
        HAT_COWBOY_SIDE,
        HAT_HARD,
        HAT_WIZARD,
        HAYKAL,
        HDD,
        HEAD_SIDE_COUGH,
        HEAD_SIDE_COUGH_SLASH,
        HEAD_SIDE_MASK,
        HEAD_SIDE_VIRUS,
        HEADER,
        HEADING,
        HEADPHONES,
        HEADPHONES_ALT,
        HEADPHONES_SIMPLE,
        HEADSET,
        HEART,
        HEART_BROKEN,
        HEART_CIRCLE_BOLT,
        HEART_CIRCLE_CHECK,
        HEART_CIRCLE_EXCLAMATION,
        HEART_CIRCLE_MINUS,
        HEART_CIRCLE_PLUS,
        HEART_CIRCLE_XMARK,
        HEART_CRACK,
        HEART_MUSIC_CAMERA_BOLT,
        HEART_PULSE,
        HEARTBEAT,
        HELICOPTER,
        HELICOPTER_SYMBOL,
        HELMET_SAFETY,
        HELMET_UN,
        HEPTAGON,
        HEXAGON,
        HEXAGON_NODES,
        HEXAGON_NODES_BOLT,
        HIGHLIGHTER,
        HIKING,
        HILL_AVALANCHE,
        HILL_ROCKSLIDE,
        HIPPO,
        HISTORY,
        HOCKEY_PUCK,
        HOLLY_BERRY,
        HOME,
        HOME_ALT,
        HOME_LG,
        HOME_LG_ALT,
        HOME_USER,
        HORSE,
        HORSE_HEAD,
        HOSPITAL,
        HOSPITAL_ALT,
        HOSPITAL_SYMBOL,
        HOSPITAL_USER,
        HOSPITAL_WIDE,
        HOT_TUB,
        HOT_TUB_PERSON,
        HOTDOG,
        HOTEL,
        HOURGLASS,
        HOURGLASS_1,
        HOURGLASS_2,
        HOURGLASS_3,
        HOURGLASS_EMPTY,
        HOURGLASS_END,
        HOURGLASS_HALF,
        HOURGLASS_START,
        HOUSE,
        HOUSE_CHIMNEY,
        HOUSE_CHIMNEY_CRACK,
        HOUSE_CHIMNEY_MEDICAL,
        HOUSE_CHIMNEY_USER,
        HOUSE_CHIMNEY_WINDOW,
        HOUSE_CIRCLE_CHECK,
        HOUSE_CIRCLE_EXCLAMATION,
        HOUSE_CIRCLE_XMARK,
        HOUSE_CRACK,
        HOUSE_DAMAGE,
        HOUSE_FIRE,
        HOUSE_FLAG,
        HOUSE_FLOOD_WATER,
        HOUSE_FLOOD_WATER_CIRCLE_ARROW_RIGHT,
        HOUSE_LAPTOP,
        HOUSE_LOCK,
        HOUSE_MEDICAL,
        HOUSE_MEDICAL_CIRCLE_CHECK,
        HOUSE_MEDICAL_CIRCLE_EXCLAMATION,
        HOUSE_MEDICAL_CIRCLE_XMARK,
        HOUSE_MEDICAL_FLAG,
        HOUSE_SIGNAL,
        HOUSE_TSUNAMI,
        HOUSE_USER,
        HRYVNIA,
        HRYVNIA_SIGN,
        HURRICANE,
        I,
        I_CURSOR,
        ICE_CREAM,
        ICICLES,
        ICONS,
        ID_BADGE,
        ID_CARD,
        ID_CARD_ALT,
        ID_CARD_CLIP,
        IGLOO,
        ILS,
        IMAGE,
        IMAGE_PORTRAIT,
        IMAGES,
        INBOX,
        INDENT,
        INDIAN_RUPEE,
        INDIAN_RUPEE_SIGN,
        INDUSTRY,
        INFINITY,
        INFO,
        INFO_CIRCLE,
        INR,
        INSTITUTION,
        ITALIC,
        J,
        JAR,
        JAR_WHEAT,
        JEDI,
        JET_FIGHTER,
        JET_FIGHTER_UP,
        JOINT,
        JOURNAL_WHILLS,
        JPY,
        JUG_DETERGENT,
        K,
        KAABA,
        KEY,
        KEYBOARD,
        KHANDA,
        KIP_SIGN,
        KISS,
        KISS_BEAM,
        KISS_WINK_HEART,
        KIT_MEDICAL,
        KITCHEN_SET,
        KIWI_BIRD,
        KRW,
        L,
        LADDER_WATER,
        LAND_MINE_ON,
        LANDMARK,
        LANDMARK_ALT,
        LANDMARK_DOME,
        LANDMARK_FLAG,
        LANGUAGE,
        LAPTOP,
        LAPTOP_CODE,
        LAPTOP_FILE,
        LAPTOP_HOUSE,
        LAPTOP_MEDICAL,
        LARI_SIGN,
        LAUGH,
        LAUGH_BEAM,
        LAUGH_SQUINT,
        LAUGH_WINK,
        LAYER_GROUP,
        LEAF,
        LEFT_LONG,
        LEFT_RIGHT,
        LEGAL,
        LEMON,
        LEO,
        LESS_THAN,
        LESS_THAN_EQUAL,
        LEVEL_DOWN,
        LEVEL_DOWN_ALT,
        LEVEL_UP,
        LEVEL_UP_ALT,
        LIBRA,
        LIFE_RING,
        LIGHTBULB,
        LINE_CHART,
        LINES_LEANING,
        LINK,
        LINK_SLASH,
        LIRA_SIGN,
        LIST,
        LIST_1_2,
        LIST_ALT,
        LIST_CHECK,
        LIST_DOTS,
        LIST_NUMERIC,
        LIST_OL,
        LIST_SQUARES,
        LIST_UL,
        LITECOIN_SIGN,
        LOCATION,
        LOCATION_ARROW,
        LOCATION_CROSSHAIRS,
        LOCATION_DOT,
        LOCATION_PIN,
        LOCATION_PIN_LOCK,
        LOCK,
        LOCK_OPEN,
        LOCUST,
        LONG_ARROW_ALT_DOWN,
        LONG_ARROW_ALT_LEFT,
        LONG_ARROW_ALT_RIGHT,
        LONG_ARROW_ALT_UP,
        LONG_ARROW_DOWN,
        LONG_ARROW_LEFT,
        LONG_ARROW_RIGHT,
        LONG_ARROW_UP,
        LOTUS,
        LOW_VISION,
        LUGGAGE_CART,
        LUNGS,
        LUNGS_VIRUS,
        M,
        MAGIC,
        MAGIC_WAND_SPARKLES,
        MAGNET,
        MAGNIFYING_GLASS,
        MAGNIFYING_GLASS_ARROW_RIGHT,
        MAGNIFYING_GLASS_CHART,
        MAGNIFYING_GLASS_DOLLAR,
        MAGNIFYING_GLASS_LOCATION,
        MAGNIFYING_GLASS_MINUS,
        MAGNIFYING_GLASS_PLUS,
        MAIL_BULK,
        MAIL_FORWARD,
        MAIL_REPLY,
        MAIL_REPLY_ALL,
        MALE,
        MANAT_SIGN,
        MAP,
        MAP_LOCATION,
        MAP_LOCATION_DOT,
        MAP_MARKED,
        MAP_MARKED_ALT,
        MAP_MARKER,
        MAP_MARKER_ALT,
        MAP_PIN,
        MAP_SIGNS,
        MARKER,
        MARS,
        MARS_AND_VENUS,
        MARS_AND_VENUS_BURST,
        MARS_DOUBLE,
        MARS_STROKE,
        MARS_STROKE_H,
        MARS_STROKE_RIGHT,
        MARS_STROKE_UP,
        MARS_STROKE_V,
        MARTINI_GLASS,
        MARTINI_GLASS_CITRUS,
        MARTINI_GLASS_EMPTY,
        MASK,
        MASK_FACE,
        MASK_VENTILATOR,
        MASKS_THEATER,
        MATTRESS_PILLOW,
        MAXIMIZE,
        MEDAL,
        MEDKIT,
        MEH,
        MEH_BLANK,
        MEH_ROLLING_EYES,
        MEMORY,
        MENORAH,
        MERCURY,
        MESSAGE,
        METEOR,
        MICROCHIP,
        MICROPHONE,
        MICROPHONE_ALT,
        MICROPHONE_ALT_SLASH,
        MICROPHONE_LINES,
        MICROPHONE_LINES_SLASH,
        MICROPHONE_SLASH,
        MICROSCOPE,
        MILL_SIGN,
        MINIMIZE,
        MINUS,
        MINUS_CIRCLE,
        MINUS_SQUARE,
        MITTEN,
        MOBILE,
        MOBILE_ALT,
        MOBILE_ANDROID,
        MOBILE_ANDROID_ALT,
        MOBILE_BUTTON,
        MOBILE_PHONE,
        MOBILE_RETRO,
        MOBILE_SCREEN,
        MOBILE_SCREEN_BUTTON,
        MOBILE_VIBRATE,
        MONEY_BILL,
        MONEY_BILL_1,
        MONEY_BILL_1_WAVE,
        MONEY_BILL_ALT,
        MONEY_BILL_TRANSFER,
        MONEY_BILL_TREND_UP,
        MONEY_BILL_WAVE,
        MONEY_BILL_WAVE_ALT,
        MONEY_BILL_WHEAT,
        MONEY_BILLS,
        MONEY_CHECK,
        MONEY_CHECK_ALT,
        MONEY_CHECK_DOLLAR,
        MONUMENT,
        MOON,
        MORTAR_BOARD,
        MORTAR_PESTLE,
        MOSQUE,
        MOSQUITO,
        MOSQUITO_NET,
        MOTORCYCLE,
        MOUND,
        MOUNTAIN,
        MOUNTAIN_CITY,
        MOUNTAIN_SUN,
        MOUSE,
        MOUSE_POINTER,
        MUG_HOT,
        MUG_SAUCER,
        MULTIPLY,
        MUSEUM,
        MUSIC,
        N,
        NAIRA_SIGN,
        NAVICON,
        NETWORK_WIRED,
        NEUTER,
        NEWSPAPER,
        NON_BINARY,
        NOT_EQUAL,
        NOTDEF,
        NOTE_STICKY,
        NOTES_MEDICAL,
        O,
        OBJECT_GROUP,
        OBJECT_UNGROUP,
        OCTAGON,
        OIL_CAN,
        OIL_WELL,
        OM,
        OTTER,
        OUTDENT,
        P,
        PAGER,
        PAINT_BRUSH,
        PAINT_ROLLER,
        PAINTBRUSH,
        PALETTE,
        PALLET,
        PANORAMA,
        PAPER_PLANE,
        PAPERCLIP,
        PARACHUTE_BOX,
        PARAGRAPH,
        PARKING,
        PASSPORT,
        PASTAFARIANISM,
        PASTE,
        PAUSE,
        PAUSE_CIRCLE,
        PAW,
        PEACE,
        PEN,
        PEN_ALT,
        PEN_CLIP,
        PEN_FANCY,
        PEN_NIB,
        PEN_RULER,
        PEN_SQUARE,
        PEN_TO_SQUARE,
        PENCIL,
        PENCIL_ALT,
        PENCIL_RULER,
        PENCIL_SQUARE,
        PENTAGON,
        PEOPLE_ARROWS,
        PEOPLE_ARROWS_LEFT_RIGHT,
        PEOPLE_CARRY,
        PEOPLE_CARRY_BOX,
        PEOPLE_GROUP,
        PEOPLE_LINE,
        PEOPLE_PULLING,
        PEOPLE_ROBBERY,
        PEOPLE_ROOF,
        PEPPER_HOT,
        PERCENT,
        PERCENTAGE,
        PERSON,
        PERSON_ARROW_DOWN_TO_LINE,
        PERSON_ARROW_UP_FROM_LINE,
        PERSON_BIKING,
        PERSON_BOOTH,
        PERSON_BREASTFEEDING,
        PERSON_BURST,
        PERSON_CANE,
        PERSON_CHALKBOARD,
        PERSON_CIRCLE_CHECK,
        PERSON_CIRCLE_EXCLAMATION,
        PERSON_CIRCLE_MINUS,
        PERSON_CIRCLE_PLUS,
        PERSON_CIRCLE_QUESTION,
        PERSON_CIRCLE_XMARK,
        PERSON_DIGGING,
        PERSON_DOTS_FROM_LINE,
        PERSON_DRESS,
        PERSON_DRESS_BURST,
        PERSON_DROWNING,
        PERSON_FALLING,
        PERSON_FALLING_BURST,
        PERSON_HALF_DRESS,
        PERSON_HARASSING,
        PERSON_HIKING,
        PERSON_MILITARY_POINTING,
        PERSON_MILITARY_RIFLE,
        PERSON_MILITARY_TO_PERSON,
        PERSON_PRAYING,
        PERSON_PREGNANT,
        PERSON_RAYS,
        PERSON_RIFLE,
        PERSON_RUNNING,
        PERSON_SHELTER,
        PERSON_SKATING,
        PERSON_SKIING,
        PERSON_SKIING_NORDIC,
        PERSON_SNOWBOARDING,
        PERSON_SWIMMING,
        PERSON_THROUGH_WINDOW,
        PERSON_WALKING,
        PERSON_WALKING_ARROW_LOOP_LEFT,
        PERSON_WALKING_ARROW_RIGHT,
        PERSON_WALKING_DASHED_LINE_ARROW_RIGHT,
        PERSON_WALKING_LUGGAGE,
        PERSON_WALKING_WITH_CANE,
        PESETA_SIGN,
        PESO_SIGN,
        PHONE,
        PHONE_ALT,
        PHONE_FLIP,
        PHONE_SLASH,
        PHONE_SQUARE,
        PHONE_SQUARE_ALT,
        PHONE_VOLUME,
        PHOTO_FILM,
        PHOTO_VIDEO,
        PICTURE_IN_PICTURE,
        PIE_CHART,
        PIGGY_BANK,
        PILLS,
        PING_PONG_PADDLE_BALL,
        PISCES,
        PIZZA_SLICE,
        PLACE_OF_WORSHIP,
        PLANE,
        PLANE_ARRIVAL,
        PLANE_CIRCLE_CHECK,
        PLANE_CIRCLE_EXCLAMATION,
        PLANE_CIRCLE_XMARK,
        PLANE_DEPARTURE,
        PLANE_LOCK,
        PLANE_SLASH,
        PLANE_UP,
        PLANT_WILT,
        PLATE_WHEAT,
        PLAY,
        PLAY_CIRCLE,
        PLUG,
        PLUG_CIRCLE_BOLT,
        PLUG_CIRCLE_CHECK,
        PLUG_CIRCLE_EXCLAMATION,
        PLUG_CIRCLE_MINUS,
        PLUG_CIRCLE_PLUS,
        PLUG_CIRCLE_XMARK,
        PLUS,
        PLUS_CIRCLE,
        PLUS_MINUS,
        PLUS_SQUARE,
        PODCAST,
        POLL,
        POLL_H,
        POO,
        POO_BOLT,
        POO_STORM,
        POOP,
        PORTRAIT,
        POUND_SIGN,
        POWER_OFF,
        PRAY,
        PRAYING_HANDS,
        PRESCRIPTION,
        PRESCRIPTION_BOTTLE,
        PRESCRIPTION_BOTTLE_ALT,
        PRESCRIPTION_BOTTLE_MEDICAL,
        PRINT,
        PROCEDURES,
        PROJECT_DIAGRAM,
        PUMP_MEDICAL,
        PUMP_SOAP,
        PUZZLE_PIECE,
        Q,
        QRCODE,
        QUESTION,
        QUESTION_CIRCLE,
        QUIDDITCH,
        QUIDDITCH_BROOM_BALL,
        QUOTE_LEFT,
        QUOTE_LEFT_ALT,
        QUOTE_RIGHT,
        QUOTE_RIGHT_ALT,
        QURAN,
        R,
        RADIATION,
        RADIATION_ALT,
        RADIO,
        RAINBOW,
        RANDOM,
        RANKING_STAR,
        RECEIPT,
        RECORD_VINYL,
        RECTANGLE_AD,
        RECTANGLE_LIST,
        RECTANGLE_TIMES,
        RECTANGLE_XMARK,
        RECYCLE,
        REDO,
        REDO_ALT,
        REFRESH,
        REGISTERED,
        REMOVE,
        REMOVE_FORMAT,
        REORDER,
        REPEAT,
        REPLY,
        REPLY_ALL,
        REPUBLICAN,
        RESTROOM,
        RETWEET,
        RIBBON,
        RIGHT_FROM_BRACKET,
        RIGHT_LEFT,
        RIGHT_LONG,
        RIGHT_TO_BRACKET,
        RING,
        RMB,
        ROAD,
        ROAD_BARRIER,
        ROAD_BRIDGE,
        ROAD_CIRCLE_CHECK,
        ROAD_CIRCLE_EXCLAMATION,
        ROAD_CIRCLE_XMARK,
        ROAD_LOCK,
        ROAD_SPIKES,
        ROBOT,
        ROCKET,
        ROD_ASCLEPIUS,
        ROD_SNAKE,
        ROTATE,
        ROTATE_BACK,
        ROTATE_BACKWARD,
        ROTATE_FORWARD,
        ROTATE_LEFT,
        ROTATE_RIGHT,
        ROUBLE,
        ROUTE,
        RSS,
        RSS_SQUARE,
        RUB,
        RUBLE,
        RUBLE_SIGN,
        RUG,
        RULER,
        RULER_COMBINED,
        RULER_HORIZONTAL,
        RULER_VERTICAL,
        RUNNING,
        RUPEE,
        RUPEE_SIGN,
        RUPIAH_SIGN,
        S,
        SACK_DOLLAR,
        SACK_XMARK,
        SAD_CRY,
        SAD_TEAR,
        SAGITTARIUS,
        SAILBOAT,
        SATELLITE,
        SATELLITE_DISH,
        SAVE,
        SCALE_BALANCED,
        SCALE_UNBALANCED,
        SCALE_UNBALANCED_FLIP,
        SCHOOL,
        SCHOOL_CIRCLE_CHECK,
        SCHOOL_CIRCLE_EXCLAMATION,
        SCHOOL_CIRCLE_XMARK,
        SCHOOL_FLAG,
        SCHOOL_LOCK,
        SCISSORS,
        SCORPIO,
        SCREWDRIVER,
        SCREWDRIVER_WRENCH,
        SCROLL,
        SCROLL_TORAH,
        SD_CARD,
        SEARCH,
        SEARCH_DOLLAR,
        SEARCH_LOCATION,
        SEARCH_MINUS,
        SEARCH_PLUS,
        SECTION,
        SEEDLING,
        SEPTAGON,
        SERVER,
        SHAPES,
        SHARE,
        SHARE_ALT,
        SHARE_ALT_SQUARE,
        SHARE_FROM_SQUARE,
        SHARE_NODES,
        SHARE_SQUARE,
        SHEET_PLASTIC,
        SHEKEL,
        SHEKEL_SIGN,
        SHEQEL,
        SHEQEL_SIGN,
        SHIELD,
        SHIELD_ALT,
        SHIELD_BLANK,
        SHIELD_CAT,
        SHIELD_DOG,
        SHIELD_HALVED,
        SHIELD_HEART,
        SHIELD_VIRUS,
        SHIP,
        SHIPPING_FAST,
        SHIRT,
        SHOE_PRINTS,
        SHOP,
        SHOP_LOCK,
        SHOP_SLASH,
        SHOPPING_BAG,
        SHOPPING_BASKET,
        SHOPPING_CART,
        SHOWER,
        SHRIMP,
        SHUFFLE,
        SHUTTLE_SPACE,
        SHUTTLE_VAN,
        SIGN,
        SIGN_HANGING,
        SIGN_IN,
        SIGN_IN_ALT,
        SIGN_LANGUAGE,
        SIGN_OUT,
        SIGN_OUT_ALT,
        SIGNAL,
        SIGNAL_5,
        SIGNAL_PERFECT,
        SIGNATURE,
        SIGNING,
        SIGNS_POST,
        SIM_CARD,
        SINGLE_QUOTE_LEFT,
        SINGLE_QUOTE_RIGHT,
        SINK,
        SITEMAP,
        SKATING,
        SKIING,
        SKIING_NORDIC,
        SKULL,
        SKULL_CROSSBONES,
        SLASH,
        SLEIGH,
        SLIDERS,
        SLIDERS_H,
        SMILE,
        SMILE_BEAM,
        SMILE_WINK,
        SMOG,
        SMOKING,
        SMOKING_BAN,
        SMS,
        SNOWBOARDING,
        SNOWFLAKE,
        SNOWMAN,
        SNOWPLOW,
        SOAP,
        SOCCER_BALL,
        SOCKS,
        SOLAR_PANEL,
        SORT,
        SORT_ALPHA_ASC,
        SORT_ALPHA_DESC,
        SORT_ALPHA_DOWN,
        SORT_ALPHA_DOWN_ALT,
        SORT_ALPHA_UP,
        SORT_ALPHA_UP_ALT,
        SORT_AMOUNT_ASC,
        SORT_AMOUNT_DESC,
        SORT_AMOUNT_DOWN,
        SORT_AMOUNT_DOWN_ALT,
        SORT_AMOUNT_UP,
        SORT_AMOUNT_UP_ALT,
        SORT_ASC,
        SORT_DESC,
        SORT_DOWN,
        SORT_NUMERIC_ASC,
        SORT_NUMERIC_DESC,
        SORT_NUMERIC_DOWN,
        SORT_NUMERIC_DOWN_ALT,
        SORT_NUMERIC_UP,
        SORT_NUMERIC_UP_ALT,
        SORT_UP,
        SPA,
        SPACE_SHUTTLE,
        SPAGHETTI_MONSTER_FLYING,
        SPELL_CHECK,
        SPIDER,
        SPINNER,
        SPIRAL,
        SPLOTCH,
        SPOON,
        SPRAY_CAN,
        SPRAY_CAN_SPARKLES,
        SPROUT,
        SQUARE,
        SQUARE_ARROW_UP_RIGHT,
        SQUARE_BINARY,
        SQUARE_CARET_DOWN,
        SQUARE_CARET_LEFT,
        SQUARE_CARET_RIGHT,
        SQUARE_CARET_UP,
        SQUARE_CHECK,
        SQUARE_ENVELOPE,
        SQUARE_FULL,
        SQUARE_H,
        SQUARE_MINUS,
        SQUARE_NFI,
        SQUARE_PARKING,
        SQUARE_PEN,
        SQUARE_PERSON_CONFINED,
        SQUARE_PHONE,
        SQUARE_PHONE_FLIP,
        SQUARE_PLUS,
        SQUARE_POLL_HORIZONTAL,
        SQUARE_POLL_VERTICAL,
        SQUARE_ROOT_ALT,
        SQUARE_ROOT_VARIABLE,
        SQUARE_RSS,
        SQUARE_SHARE_NODES,
        SQUARE_UP_RIGHT,
        SQUARE_VIRUS,
        SQUARE_XMARK,
        STAFF_AESCULAPIUS,
        STAFF_SNAKE,
        STAIRS,
        STAMP,
        STAPLER,
        STAR,
        STAR_AND_CRESCENT,
        STAR_HALF,
        STAR_HALF_ALT,
        STAR_HALF_STROKE,
        STAR_OF_DAVID,
        STAR_OF_LIFE,
        STEP_BACKWARD,
        STEP_FORWARD,
        STERLING_SIGN,
        STETHOSCOPE,
        STICKY_NOTE,
        STOP,
        STOP_CIRCLE,
        STOPWATCH,
        STOPWATCH_20,
        STORE,
        STORE_ALT,
        STORE_ALT_SLASH,
        STORE_SLASH,
        STREAM,
        STREET_VIEW,
        STRIKETHROUGH,
        STROOPWAFEL,
        SUBSCRIPT,
        SUBTRACT,
        SUBWAY,
        SUITCASE,
        SUITCASE_MEDICAL,
        SUITCASE_ROLLING,
        SUN,
        SUN_PLANT_WILT,
        SUPERSCRIPT,
        SURPRISE,
        SWATCHBOOK,
        SWIMMER,
        SWIMMING_POOL,
        SYNAGOGUE,
        SYNC,
        SYNC_ALT,
        SYRINGE,
        T,
        T_SHIRT,
        TABLE,
        TABLE_CELLS,
        TABLE_CELLS_COLUMN_LOCK,
        TABLE_CELLS_LARGE,
        TABLE_CELLS_ROW_LOCK,
        TABLE_CELLS_ROW_UNLOCK,
        TABLE_COLUMNS,
        TABLE_LIST,
        TABLE_TENNIS,
        TABLE_TENNIS_PADDLE_BALL,
        TABLET,
        TABLET_ALT,
        TABLET_ANDROID,
        TABLET_BUTTON,
        TABLET_SCREEN_BUTTON,
        TABLETS,
        TACHOGRAPH_DIGITAL,
        TACHOMETER,
        TACHOMETER_ALT,
        TACHOMETER_ALT_AVERAGE,
        TACHOMETER_ALT_FAST,
        TACHOMETER_AVERAGE,
        TACHOMETER_FAST,
        TAG,
        TAGS,
        TANAKH,
        TAPE,
        TARP,
        TARP_DROPLET,
        TASKS,
        TASKS_ALT,
        TAURUS,
        TAXI,
        TEETH,
        TEETH_OPEN,
        TELETYPE,
        TELEVISION,
        TEMPERATURE_0,
        TEMPERATURE_1,
        TEMPERATURE_2,
        TEMPERATURE_3,
        TEMPERATURE_4,
        TEMPERATURE_ARROW_DOWN,
        TEMPERATURE_ARROW_UP,
        TEMPERATURE_DOWN,
        TEMPERATURE_EMPTY,
        TEMPERATURE_FULL,
        TEMPERATURE_HALF,
        TEMPERATURE_HIGH,
        TEMPERATURE_LOW,
        TEMPERATURE_QUARTER,
        TEMPERATURE_THREE_QUARTERS,
        TEMPERATURE_UP,
        TENGE,
        TENGE_SIGN,
        TENT,
        TENT_ARROW_DOWN_TO_LINE,
        TENT_ARROW_LEFT_RIGHT,
        TENT_ARROW_TURN_LEFT,
        TENT_ARROWS_DOWN,
        TENTS,
        TERMINAL,
        TEXT_HEIGHT,
        TEXT_SLASH,
        TEXT_WIDTH,
        TH,
        TH_LARGE,
        TH_LIST,
        THEATER_MASKS,
        THERMOMETER,
        THERMOMETER_0,
        THERMOMETER_1,
        THERMOMETER_2,
        THERMOMETER_3,
        THERMOMETER_4,
        THERMOMETER_EMPTY,
        THERMOMETER_FULL,
        THERMOMETER_HALF,
        THERMOMETER_QUARTER,
        THERMOMETER_THREE_QUARTERS,
        THUMB_TACK,
        THUMB_TACK_SLASH,
        THUMBS_DOWN,
        THUMBS_UP,
        THUMBTACK,
        THUMBTACK_SLASH,
        THUNDERSTORM,
        TICKET,
        TICKET_ALT,
        TICKET_SIMPLE,
        TIMELINE,
        TIMES,
        TIMES_CIRCLE,
        TIMES_RECTANGLE,
        TIMES_SQUARE,
        TINT,
        TINT_SLASH,
        TIRED,
        TOGGLE_OFF,
        TOGGLE_ON,
        TOILET,
        TOILET_PAPER,
        TOILET_PAPER_ALT,
        TOILET_PAPER_BLANK,
        TOILET_PAPER_SLASH,
        TOILET_PORTABLE,
        TOILETS_PORTABLE,
        TOOLBOX,
        TOOLS,
        TOOTH,
        TORAH,
        TORII_GATE,
        TORNADO,
        TOWER_BROADCAST,
        TOWER_CELL,
        TOWER_OBSERVATION,
        TRACTOR,
        TRADEMARK,
        TRAFFIC_LIGHT,
        TRAILER,
        TRAIN,
        TRAIN_SUBWAY,
        TRAIN_TRAM,
        TRAM,
        TRANSGENDER,
        TRANSGENDER_ALT,
        TRASH,
        TRASH_ALT,
        TRASH_ARROW_UP,
        TRASH_CAN,
        TRASH_CAN_ARROW_UP,
        TRASH_RESTORE,
        TRASH_RESTORE_ALT,
        TREE,
        TREE_CITY,
        TRIANGLE_CIRCLE_SQUARE,
        TRIANGLE_EXCLAMATION,
        TROPHY,
        TROWEL,
        TROWEL_BRICKS,
        TRUCK,
        TRUCK_ARROW_RIGHT,
        TRUCK_DROPLET,
        TRUCK_FAST,
        TRUCK_FIELD,
        TRUCK_FIELD_UN,
        TRUCK_FRONT,
        TRUCK_LOADING,
        TRUCK_MEDICAL,
        TRUCK_MONSTER,
        TRUCK_MOVING,
        TRUCK_PICKUP,
        TRUCK_PLANE,
        TRUCK_RAMP_BOX,
        TRY,
        TSHIRT,
        TTY,
        TURKISH_LIRA,
        TURKISH_LIRA_SIGN,
        TURN_DOWN,
        TURN_UP,
        TV,
        TV_ALT,
        U,
        UMBRELLA,
        UMBRELLA_BEACH,
        UNDERLINE,
        UNDO,
        UNDO_ALT,
        UNIVERSAL_ACCESS,
        UNIVERSITY,
        UNLINK,
        UNLOCK,
        UNLOCK_ALT,
        UNLOCK_KEYHOLE,
        UNSORTED,
        UP_DOWN,
        UP_DOWN_LEFT_RIGHT,
        UP_LONG,
        UP_RIGHT_AND_DOWN_LEFT_FROM_CENTER,
        UP_RIGHT_FROM_SQUARE,
        UPLOAD,
        USD,
        USER,
        USER_ALT,
        USER_ALT_SLASH,
        USER_ASTRONAUT,
        USER_CHECK,
        USER_CIRCLE,
        USER_CLOCK,
        USER_COG,
        USER_DOCTOR,
        USER_EDIT,
        USER_FRIENDS,
        USER_GEAR,
        USER_GRADUATE,
        USER_GROUP,
        USER_INJURED,
        USER_LARGE,
        USER_LARGE_SLASH,
        USER_LOCK,
        USER_MD,
        USER_MINUS,
        USER_NINJA,
        USER_NURSE,
        USER_PEN,
        USER_PLUS,
        USER_SECRET,
        USER_SHIELD,
        USER_SLASH,
        USER_TAG,
        USER_TIE,
        USER_TIMES,
        USER_XMARK,
        USERS,
        USERS_BETWEEN_LINES,
        USERS_COG,
        USERS_GEAR,
        USERS_LINE,
        USERS_RAYS,
        USERS_RECTANGLE,
        USERS_SLASH,
        USERS_VIEWFINDER,
        UTENSIL_SPOON,
        UTENSILS,
        V,
        VAN_SHUTTLE,
        VAULT,
        VCARD,
        VECTOR_POLYGON,
        VENUS,
        VENUS_DOUBLE,
        VENUS_MARS,
        VEST,
        VEST_PATCHES,
        VIAL,
        VIAL_CIRCLE_CHECK,
        VIAL_VIRUS,
        VIALS,
        VIDEO,
        VIDEO_CAMERA,
        VIDEO_SLASH,
        VIHARA,
        VIRGO,
        VIRUS,
        VIRUS_COVID,
        VIRUS_COVID_SLASH,
        VIRUS_SLASH,
        VIRUSES,
        VOICEMAIL,
        VOLCANO,
        VOLLEYBALL,
        VOLLEYBALL_BALL,
        VOLUME,
        VOLUME_CONTROL_PHONE,
        VOLUME_DOWN,
        VOLUME_HIGH,
        VOLUME_LOW,
        VOLUME_MEDIUM,
        VOLUME_MUTE,
        VOLUME_OFF,
        VOLUME_TIMES,
        VOLUME_UP,
        VOLUME_XMARK,
        VOTE_YEA,
        VR_CARDBOARD,
        W,
        WALKIE_TALKIE,
        WALKING,
        WALLET,
        WAND_MAGIC,
        WAND_MAGIC_SPARKLES,
        WAND_SPARKLES,
        WAREHOUSE,
        WARNING,
        WATER,
        WATER_LADDER,
        WAVE_SQUARE,
        WEB_AWESOME,
        WEIGHT,
        WEIGHT_HANGING,
        WEIGHT_SCALE,
        WHEAT_ALT,
        WHEAT_AWN,
        WHEAT_AWN_CIRCLE_EXCLAMATION,
        WHEELCHAIR,
        WHEELCHAIR_ALT,
        WHEELCHAIR_MOVE,
        WHISKEY_GLASS,
        WIFI,
        WIFI_3,
        WIFI_STRONG,
        WIND,
        WINDOW_CLOSE,
        WINDOW_MAXIMIZE,
        WINDOW_MINIMIZE,
        WINDOW_RESTORE,
        WINE_BOTTLE,
        WINE_GLASS,
        WINE_GLASS_ALT,
        WINE_GLASS_EMPTY,
        WON,
        WON_SIGN,
        WORM,
        WRENCH,
        X,
        X_RAY,
        XMARK,
        XMARK_CIRCLE,
        XMARK_SQUARE,
        XMARKS_LINES,
        Y,
        YEN,
        YEN_SIGN,
        YIN_YANG,
        Z,
        ZAP,
    ];
}

/// Os ícones `fa-regular`: 273.
pub mod regular {
    use super::{Icon, Style};

    /// `fa-regular fa-address-book`.
    pub const ADDRESS_BOOK: Icon =
        Icon::new(Style::Regular, "address-book", '\u{f2b9}', "\u{f2b9}");
    /// `fa-regular fa-address-card`.
    pub const ADDRESS_CARD: Icon =
        Icon::new(Style::Regular, "address-card", '\u{f2bb}', "\u{f2bb}");
    /// `fa-regular fa-alarm-clock`.
    pub const ALARM_CLOCK: Icon = Icon::new(Style::Regular, "alarm-clock", '\u{f34e}', "\u{f34e}");
    /// `fa-regular fa-angry`.
    pub const ANGRY: Icon = Icon::new(Style::Regular, "angry", '\u{f556}', "\u{f556}");
    /// `fa-regular fa-arrow-alt-circle-down`.
    pub const ARROW_ALT_CIRCLE_DOWN: Icon = Icon::new(
        Style::Regular,
        "arrow-alt-circle-down",
        '\u{f358}',
        "\u{f358}",
    );
    /// `fa-regular fa-arrow-alt-circle-left`.
    pub const ARROW_ALT_CIRCLE_LEFT: Icon = Icon::new(
        Style::Regular,
        "arrow-alt-circle-left",
        '\u{f359}',
        "\u{f359}",
    );
    /// `fa-regular fa-arrow-alt-circle-right`.
    pub const ARROW_ALT_CIRCLE_RIGHT: Icon = Icon::new(
        Style::Regular,
        "arrow-alt-circle-right",
        '\u{f35a}',
        "\u{f35a}",
    );
    /// `fa-regular fa-arrow-alt-circle-up`.
    pub const ARROW_ALT_CIRCLE_UP: Icon = Icon::new(
        Style::Regular,
        "arrow-alt-circle-up",
        '\u{f35b}',
        "\u{f35b}",
    );
    /// `fa-regular fa-bar-chart`.
    pub const BAR_CHART: Icon = Icon::new(Style::Regular, "bar-chart", '\u{f080}', "\u{f080}");
    /// `fa-regular fa-bell`.
    pub const BELL: Icon = Icon::new(Style::Regular, "bell", '\u{f0f3}', "\u{f0f3}");
    /// `fa-regular fa-bell-slash`.
    pub const BELL_SLASH: Icon = Icon::new(Style::Regular, "bell-slash", '\u{f1f6}', "\u{f1f6}");
    /// `fa-regular fa-bookmark`.
    pub const BOOKMARK: Icon = Icon::new(Style::Regular, "bookmark", '\u{f02e}', "\u{f02e}");
    /// `fa-regular fa-building`.
    pub const BUILDING: Icon = Icon::new(Style::Regular, "building", '\u{f1ad}', "\u{f1ad}");
    /// `fa-regular fa-calendar`.
    pub const CALENDAR: Icon = Icon::new(Style::Regular, "calendar", '\u{f133}', "\u{f133}");
    /// `fa-regular fa-calendar-alt`.
    pub const CALENDAR_ALT: Icon =
        Icon::new(Style::Regular, "calendar-alt", '\u{f073}', "\u{f073}");
    /// `fa-regular fa-calendar-check`.
    pub const CALENDAR_CHECK: Icon =
        Icon::new(Style::Regular, "calendar-check", '\u{f274}', "\u{f274}");
    /// `fa-regular fa-calendar-days`.
    pub const CALENDAR_DAYS: Icon =
        Icon::new(Style::Regular, "calendar-days", '\u{f073}', "\u{f073}");
    /// `fa-regular fa-calendar-minus`.
    pub const CALENDAR_MINUS: Icon =
        Icon::new(Style::Regular, "calendar-minus", '\u{f272}', "\u{f272}");
    /// `fa-regular fa-calendar-plus`.
    pub const CALENDAR_PLUS: Icon =
        Icon::new(Style::Regular, "calendar-plus", '\u{f271}', "\u{f271}");
    /// `fa-regular fa-calendar-times`.
    pub const CALENDAR_TIMES: Icon =
        Icon::new(Style::Regular, "calendar-times", '\u{f273}', "\u{f273}");
    /// `fa-regular fa-calendar-xmark`.
    pub const CALENDAR_XMARK: Icon =
        Icon::new(Style::Regular, "calendar-xmark", '\u{f273}', "\u{f273}");
    /// `fa-regular fa-camera`.
    pub const CAMERA: Icon = Icon::new(Style::Regular, "camera", '\u{f030}', "\u{f030}");
    /// `fa-regular fa-camera-alt`.
    pub const CAMERA_ALT: Icon = Icon::new(Style::Regular, "camera-alt", '\u{f030}', "\u{f030}");
    /// `fa-regular fa-caret-square-down`.
    pub const CARET_SQUARE_DOWN: Icon =
        Icon::new(Style::Regular, "caret-square-down", '\u{f150}', "\u{f150}");
    /// `fa-regular fa-caret-square-left`.
    pub const CARET_SQUARE_LEFT: Icon =
        Icon::new(Style::Regular, "caret-square-left", '\u{f191}', "\u{f191}");
    /// `fa-regular fa-caret-square-right`.
    pub const CARET_SQUARE_RIGHT: Icon =
        Icon::new(Style::Regular, "caret-square-right", '\u{f152}', "\u{f152}");
    /// `fa-regular fa-caret-square-up`.
    pub const CARET_SQUARE_UP: Icon =
        Icon::new(Style::Regular, "caret-square-up", '\u{f151}', "\u{f151}");
    /// `fa-regular fa-chart-bar`.
    pub const CHART_BAR: Icon = Icon::new(Style::Regular, "chart-bar", '\u{f080}', "\u{f080}");
    /// `fa-regular fa-check-circle`.
    pub const CHECK_CIRCLE: Icon =
        Icon::new(Style::Regular, "check-circle", '\u{f058}', "\u{f058}");
    /// `fa-regular fa-check-square`.
    pub const CHECK_SQUARE: Icon =
        Icon::new(Style::Regular, "check-square", '\u{f14a}', "\u{f14a}");
    /// `fa-regular fa-chess-bishop`.
    pub const CHESS_BISHOP: Icon =
        Icon::new(Style::Regular, "chess-bishop", '\u{f43a}', "\u{f43a}");
    /// `fa-regular fa-chess-king`.
    pub const CHESS_KING: Icon = Icon::new(Style::Regular, "chess-king", '\u{f43f}', "\u{f43f}");
    /// `fa-regular fa-chess-knight`.
    pub const CHESS_KNIGHT: Icon =
        Icon::new(Style::Regular, "chess-knight", '\u{f441}', "\u{f441}");
    /// `fa-regular fa-chess-pawn`.
    pub const CHESS_PAWN: Icon = Icon::new(Style::Regular, "chess-pawn", '\u{f443}', "\u{f443}");
    /// `fa-regular fa-chess-queen`.
    pub const CHESS_QUEEN: Icon = Icon::new(Style::Regular, "chess-queen", '\u{f445}', "\u{f445}");
    /// `fa-regular fa-chess-rook`.
    pub const CHESS_ROOK: Icon = Icon::new(Style::Regular, "chess-rook", '\u{f447}', "\u{f447}");
    /// `fa-regular fa-circle`.
    pub const CIRCLE: Icon = Icon::new(Style::Regular, "circle", '\u{f111}', "\u{f111}");
    /// `fa-regular fa-circle-check`.
    pub const CIRCLE_CHECK: Icon =
        Icon::new(Style::Regular, "circle-check", '\u{f058}', "\u{f058}");
    /// `fa-regular fa-circle-dot`.
    pub const CIRCLE_DOT: Icon = Icon::new(Style::Regular, "circle-dot", '\u{f192}', "\u{f192}");
    /// `fa-regular fa-circle-down`.
    pub const CIRCLE_DOWN: Icon = Icon::new(Style::Regular, "circle-down", '\u{f358}', "\u{f358}");
    /// `fa-regular fa-circle-left`.
    pub const CIRCLE_LEFT: Icon = Icon::new(Style::Regular, "circle-left", '\u{f359}', "\u{f359}");
    /// `fa-regular fa-circle-pause`.
    pub const CIRCLE_PAUSE: Icon =
        Icon::new(Style::Regular, "circle-pause", '\u{f28b}', "\u{f28b}");
    /// `fa-regular fa-circle-play`.
    pub const CIRCLE_PLAY: Icon = Icon::new(Style::Regular, "circle-play", '\u{f144}', "\u{f144}");
    /// `fa-regular fa-circle-question`.
    pub const CIRCLE_QUESTION: Icon =
        Icon::new(Style::Regular, "circle-question", '\u{f059}', "\u{f059}");
    /// `fa-regular fa-circle-right`.
    pub const CIRCLE_RIGHT: Icon =
        Icon::new(Style::Regular, "circle-right", '\u{f35a}', "\u{f35a}");
    /// `fa-regular fa-circle-stop`.
    pub const CIRCLE_STOP: Icon = Icon::new(Style::Regular, "circle-stop", '\u{f28d}', "\u{f28d}");
    /// `fa-regular fa-circle-up`.
    pub const CIRCLE_UP: Icon = Icon::new(Style::Regular, "circle-up", '\u{f35b}', "\u{f35b}");
    /// `fa-regular fa-circle-user`.
    pub const CIRCLE_USER: Icon = Icon::new(Style::Regular, "circle-user", '\u{f2bd}', "\u{f2bd}");
    /// `fa-regular fa-circle-xmark`.
    pub const CIRCLE_XMARK: Icon =
        Icon::new(Style::Regular, "circle-xmark", '\u{f057}', "\u{f057}");
    /// `fa-regular fa-clipboard`.
    pub const CLIPBOARD: Icon = Icon::new(Style::Regular, "clipboard", '\u{f328}', "\u{f328}");
    /// `fa-regular fa-clock`.
    pub const CLOCK: Icon = Icon::new(Style::Regular, "clock", '\u{f017}', "\u{f017}");
    /// `fa-regular fa-clock-four`.
    pub const CLOCK_FOUR: Icon = Icon::new(Style::Regular, "clock-four", '\u{f017}', "\u{f017}");
    /// `fa-regular fa-clone`.
    pub const CLONE: Icon = Icon::new(Style::Regular, "clone", '\u{f24d}', "\u{f24d}");
    /// `fa-regular fa-closed-captioning`.
    pub const CLOSED_CAPTIONING: Icon =
        Icon::new(Style::Regular, "closed-captioning", '\u{f20a}', "\u{f20a}");
    /// `fa-regular fa-cloud`.
    pub const CLOUD: Icon = Icon::new(Style::Regular, "cloud", '\u{f0c2}', "\u{f0c2}");
    /// `fa-regular fa-comment`.
    pub const COMMENT: Icon = Icon::new(Style::Regular, "comment", '\u{f075}', "\u{f075}");
    /// `fa-regular fa-comment-alt`.
    pub const COMMENT_ALT: Icon = Icon::new(Style::Regular, "comment-alt", '\u{f27a}', "\u{f27a}");
    /// `fa-regular fa-comment-dots`.
    pub const COMMENT_DOTS: Icon =
        Icon::new(Style::Regular, "comment-dots", '\u{f4ad}', "\u{f4ad}");
    /// `fa-regular fa-commenting`.
    pub const COMMENTING: Icon = Icon::new(Style::Regular, "commenting", '\u{f4ad}', "\u{f4ad}");
    /// `fa-regular fa-comments`.
    pub const COMMENTS: Icon = Icon::new(Style::Regular, "comments", '\u{f086}', "\u{f086}");
    /// `fa-regular fa-compass`.
    pub const COMPASS: Icon = Icon::new(Style::Regular, "compass", '\u{f14e}', "\u{f14e}");
    /// `fa-regular fa-contact-book`.
    pub const CONTACT_BOOK: Icon =
        Icon::new(Style::Regular, "contact-book", '\u{f2b9}', "\u{f2b9}");
    /// `fa-regular fa-contact-card`.
    pub const CONTACT_CARD: Icon =
        Icon::new(Style::Regular, "contact-card", '\u{f2bb}', "\u{f2bb}");
    /// `fa-regular fa-copy`.
    pub const COPY: Icon = Icon::new(Style::Regular, "copy", '\u{f0c5}', "\u{f0c5}");
    /// `fa-regular fa-copyright`.
    pub const COPYRIGHT: Icon = Icon::new(Style::Regular, "copyright", '\u{f1f9}', "\u{f1f9}");
    /// `fa-regular fa-credit-card`.
    pub const CREDIT_CARD: Icon = Icon::new(Style::Regular, "credit-card", '\u{f09d}', "\u{f09d}");
    /// `fa-regular fa-credit-card-alt`.
    pub const CREDIT_CARD_ALT: Icon =
        Icon::new(Style::Regular, "credit-card-alt", '\u{f09d}', "\u{f09d}");
    /// `fa-regular fa-dizzy`.
    pub const DIZZY: Icon = Icon::new(Style::Regular, "dizzy", '\u{f567}', "\u{f567}");
    /// `fa-regular fa-dot-circle`.
    pub const DOT_CIRCLE: Icon = Icon::new(Style::Regular, "dot-circle", '\u{f192}', "\u{f192}");
    /// `fa-regular fa-drivers-license`.
    pub const DRIVERS_LICENSE: Icon =
        Icon::new(Style::Regular, "drivers-license", '\u{f2c2}', "\u{f2c2}");
    /// `fa-regular fa-edit`.
    pub const EDIT: Icon = Icon::new(Style::Regular, "edit", '\u{f044}', "\u{f044}");
    /// `fa-regular fa-envelope`.
    pub const ENVELOPE: Icon = Icon::new(Style::Regular, "envelope", '\u{f0e0}', "\u{f0e0}");
    /// `fa-regular fa-envelope-open`.
    pub const ENVELOPE_OPEN: Icon =
        Icon::new(Style::Regular, "envelope-open", '\u{f2b6}', "\u{f2b6}");
    /// `fa-regular fa-eye`.
    pub const EYE: Icon = Icon::new(Style::Regular, "eye", '\u{f06e}', "\u{f06e}");
    /// `fa-regular fa-eye-slash`.
    pub const EYE_SLASH: Icon = Icon::new(Style::Regular, "eye-slash", '\u{f070}', "\u{f070}");
    /// `fa-regular fa-face-angry`.
    pub const FACE_ANGRY: Icon = Icon::new(Style::Regular, "face-angry", '\u{f556}', "\u{f556}");
    /// `fa-regular fa-face-dizzy`.
    pub const FACE_DIZZY: Icon = Icon::new(Style::Regular, "face-dizzy", '\u{f567}', "\u{f567}");
    /// `fa-regular fa-face-flushed`.
    pub const FACE_FLUSHED: Icon =
        Icon::new(Style::Regular, "face-flushed", '\u{f579}', "\u{f579}");
    /// `fa-regular fa-face-frown`.
    pub const FACE_FROWN: Icon = Icon::new(Style::Regular, "face-frown", '\u{f119}', "\u{f119}");
    /// `fa-regular fa-face-frown-open`.
    pub const FACE_FROWN_OPEN: Icon =
        Icon::new(Style::Regular, "face-frown-open", '\u{f57a}', "\u{f57a}");
    /// `fa-regular fa-face-grimace`.
    pub const FACE_GRIMACE: Icon =
        Icon::new(Style::Regular, "face-grimace", '\u{f57f}', "\u{f57f}");
    /// `fa-regular fa-face-grin`.
    pub const FACE_GRIN: Icon = Icon::new(Style::Regular, "face-grin", '\u{f580}', "\u{f580}");
    /// `fa-regular fa-face-grin-beam`.
    pub const FACE_GRIN_BEAM: Icon =
        Icon::new(Style::Regular, "face-grin-beam", '\u{f582}', "\u{f582}");
    /// `fa-regular fa-face-grin-beam-sweat`.
    pub const FACE_GRIN_BEAM_SWEAT: Icon = Icon::new(
        Style::Regular,
        "face-grin-beam-sweat",
        '\u{f583}',
        "\u{f583}",
    );
    /// `fa-regular fa-face-grin-hearts`.
    pub const FACE_GRIN_HEARTS: Icon =
        Icon::new(Style::Regular, "face-grin-hearts", '\u{f584}', "\u{f584}");
    /// `fa-regular fa-face-grin-squint`.
    pub const FACE_GRIN_SQUINT: Icon =
        Icon::new(Style::Regular, "face-grin-squint", '\u{f585}', "\u{f585}");
    /// `fa-regular fa-face-grin-squint-tears`.
    pub const FACE_GRIN_SQUINT_TEARS: Icon = Icon::new(
        Style::Regular,
        "face-grin-squint-tears",
        '\u{f586}',
        "\u{f586}",
    );
    /// `fa-regular fa-face-grin-stars`.
    pub const FACE_GRIN_STARS: Icon =
        Icon::new(Style::Regular, "face-grin-stars", '\u{f587}', "\u{f587}");
    /// `fa-regular fa-face-grin-tears`.
    pub const FACE_GRIN_TEARS: Icon =
        Icon::new(Style::Regular, "face-grin-tears", '\u{f588}', "\u{f588}");
    /// `fa-regular fa-face-grin-tongue`.
    pub const FACE_GRIN_TONGUE: Icon =
        Icon::new(Style::Regular, "face-grin-tongue", '\u{f589}', "\u{f589}");
    /// `fa-regular fa-face-grin-tongue-squint`.
    pub const FACE_GRIN_TONGUE_SQUINT: Icon = Icon::new(
        Style::Regular,
        "face-grin-tongue-squint",
        '\u{f58a}',
        "\u{f58a}",
    );
    /// `fa-regular fa-face-grin-tongue-wink`.
    pub const FACE_GRIN_TONGUE_WINK: Icon = Icon::new(
        Style::Regular,
        "face-grin-tongue-wink",
        '\u{f58b}',
        "\u{f58b}",
    );
    /// `fa-regular fa-face-grin-wide`.
    pub const FACE_GRIN_WIDE: Icon =
        Icon::new(Style::Regular, "face-grin-wide", '\u{f581}', "\u{f581}");
    /// `fa-regular fa-face-grin-wink`.
    pub const FACE_GRIN_WINK: Icon =
        Icon::new(Style::Regular, "face-grin-wink", '\u{f58c}', "\u{f58c}");
    /// `fa-regular fa-face-kiss`.
    pub const FACE_KISS: Icon = Icon::new(Style::Regular, "face-kiss", '\u{f596}', "\u{f596}");
    /// `fa-regular fa-face-kiss-beam`.
    pub const FACE_KISS_BEAM: Icon =
        Icon::new(Style::Regular, "face-kiss-beam", '\u{f597}', "\u{f597}");
    /// `fa-regular fa-face-kiss-wink-heart`.
    pub const FACE_KISS_WINK_HEART: Icon = Icon::new(
        Style::Regular,
        "face-kiss-wink-heart",
        '\u{f598}',
        "\u{f598}",
    );
    /// `fa-regular fa-face-laugh`.
    pub const FACE_LAUGH: Icon = Icon::new(Style::Regular, "face-laugh", '\u{f599}', "\u{f599}");
    /// `fa-regular fa-face-laugh-beam`.
    pub const FACE_LAUGH_BEAM: Icon =
        Icon::new(Style::Regular, "face-laugh-beam", '\u{f59a}', "\u{f59a}");
    /// `fa-regular fa-face-laugh-squint`.
    pub const FACE_LAUGH_SQUINT: Icon =
        Icon::new(Style::Regular, "face-laugh-squint", '\u{f59b}', "\u{f59b}");
    /// `fa-regular fa-face-laugh-wink`.
    pub const FACE_LAUGH_WINK: Icon =
        Icon::new(Style::Regular, "face-laugh-wink", '\u{f59c}', "\u{f59c}");
    /// `fa-regular fa-face-meh`.
    pub const FACE_MEH: Icon = Icon::new(Style::Regular, "face-meh", '\u{f11a}', "\u{f11a}");
    /// `fa-regular fa-face-meh-blank`.
    pub const FACE_MEH_BLANK: Icon =
        Icon::new(Style::Regular, "face-meh-blank", '\u{f5a4}', "\u{f5a4}");
    /// `fa-regular fa-face-rolling-eyes`.
    pub const FACE_ROLLING_EYES: Icon =
        Icon::new(Style::Regular, "face-rolling-eyes", '\u{f5a5}', "\u{f5a5}");
    /// `fa-regular fa-face-sad-cry`.
    pub const FACE_SAD_CRY: Icon =
        Icon::new(Style::Regular, "face-sad-cry", '\u{f5b3}', "\u{f5b3}");
    /// `fa-regular fa-face-sad-tear`.
    pub const FACE_SAD_TEAR: Icon =
        Icon::new(Style::Regular, "face-sad-tear", '\u{f5b4}', "\u{f5b4}");
    /// `fa-regular fa-face-smile`.
    pub const FACE_SMILE: Icon = Icon::new(Style::Regular, "face-smile", '\u{f118}', "\u{f118}");
    /// `fa-regular fa-face-smile-beam`.
    pub const FACE_SMILE_BEAM: Icon =
        Icon::new(Style::Regular, "face-smile-beam", '\u{f5b8}', "\u{f5b8}");
    /// `fa-regular fa-face-smile-wink`.
    pub const FACE_SMILE_WINK: Icon =
        Icon::new(Style::Regular, "face-smile-wink", '\u{f4da}', "\u{f4da}");
    /// `fa-regular fa-face-surprise`.
    pub const FACE_SURPRISE: Icon =
        Icon::new(Style::Regular, "face-surprise", '\u{f5c2}', "\u{f5c2}");
    /// `fa-regular fa-face-tired`.
    pub const FACE_TIRED: Icon = Icon::new(Style::Regular, "face-tired", '\u{f5c8}', "\u{f5c8}");
    /// `fa-regular fa-file`.
    pub const FILE: Icon = Icon::new(Style::Regular, "file", '\u{f15b}', "\u{f15b}");
    /// `fa-regular fa-file-alt`.
    pub const FILE_ALT: Icon = Icon::new(Style::Regular, "file-alt", '\u{f15c}', "\u{f15c}");
    /// `fa-regular fa-file-archive`.
    pub const FILE_ARCHIVE: Icon =
        Icon::new(Style::Regular, "file-archive", '\u{f1c6}', "\u{f1c6}");
    /// `fa-regular fa-file-audio`.
    pub const FILE_AUDIO: Icon = Icon::new(Style::Regular, "file-audio", '\u{f1c7}', "\u{f1c7}");
    /// `fa-regular fa-file-clipboard`.
    pub const FILE_CLIPBOARD: Icon =
        Icon::new(Style::Regular, "file-clipboard", '\u{f0ea}', "\u{f0ea}");
    /// `fa-regular fa-file-code`.
    pub const FILE_CODE: Icon = Icon::new(Style::Regular, "file-code", '\u{f1c9}', "\u{f1c9}");
    /// `fa-regular fa-file-excel`.
    pub const FILE_EXCEL: Icon = Icon::new(Style::Regular, "file-excel", '\u{f1c3}', "\u{f1c3}");
    /// `fa-regular fa-file-image`.
    pub const FILE_IMAGE: Icon = Icon::new(Style::Regular, "file-image", '\u{f1c5}', "\u{f1c5}");
    /// `fa-regular fa-file-lines`.
    pub const FILE_LINES: Icon = Icon::new(Style::Regular, "file-lines", '\u{f15c}', "\u{f15c}");
    /// `fa-regular fa-file-pdf`.
    pub const FILE_PDF: Icon = Icon::new(Style::Regular, "file-pdf", '\u{f1c1}', "\u{f1c1}");
    /// `fa-regular fa-file-powerpoint`.
    pub const FILE_POWERPOINT: Icon =
        Icon::new(Style::Regular, "file-powerpoint", '\u{f1c4}', "\u{f1c4}");
    /// `fa-regular fa-file-text`.
    pub const FILE_TEXT: Icon = Icon::new(Style::Regular, "file-text", '\u{f15c}', "\u{f15c}");
    /// `fa-regular fa-file-video`.
    pub const FILE_VIDEO: Icon = Icon::new(Style::Regular, "file-video", '\u{f1c8}', "\u{f1c8}");
    /// `fa-regular fa-file-word`.
    pub const FILE_WORD: Icon = Icon::new(Style::Regular, "file-word", '\u{f1c2}', "\u{f1c2}");
    /// `fa-regular fa-file-zipper`.
    pub const FILE_ZIPPER: Icon = Icon::new(Style::Regular, "file-zipper", '\u{f1c6}', "\u{f1c6}");
    /// `fa-regular fa-flag`.
    pub const FLAG: Icon = Icon::new(Style::Regular, "flag", '\u{f024}', "\u{f024}");
    /// `fa-regular fa-floppy-disk`.
    pub const FLOPPY_DISK: Icon = Icon::new(Style::Regular, "floppy-disk", '\u{f0c7}', "\u{f0c7}");
    /// `fa-regular fa-flushed`.
    pub const FLUSHED: Icon = Icon::new(Style::Regular, "flushed", '\u{f579}', "\u{f579}");
    /// `fa-regular fa-folder`.
    pub const FOLDER: Icon = Icon::new(Style::Regular, "folder", '\u{f07b}', "\u{f07b}");
    /// `fa-regular fa-folder-blank`.
    pub const FOLDER_BLANK: Icon =
        Icon::new(Style::Regular, "folder-blank", '\u{f07b}', "\u{f07b}");
    /// `fa-regular fa-folder-closed`.
    pub const FOLDER_CLOSED: Icon =
        Icon::new(Style::Regular, "folder-closed", '\u{e185}', "\u{e185}");
    /// `fa-regular fa-folder-open`.
    pub const FOLDER_OPEN: Icon = Icon::new(Style::Regular, "folder-open", '\u{f07c}', "\u{f07c}");
    /// `fa-regular fa-font-awesome`.
    pub const FONT_AWESOME: Icon =
        Icon::new(Style::Regular, "font-awesome", '\u{f2b4}', "\u{f2b4}");
    /// `fa-regular fa-font-awesome-flag`.
    pub const FONT_AWESOME_FLAG: Icon =
        Icon::new(Style::Regular, "font-awesome-flag", '\u{f2b4}', "\u{f2b4}");
    /// `fa-regular fa-font-awesome-logo-full`.
    pub const FONT_AWESOME_LOGO_FULL: Icon = Icon::new(
        Style::Regular,
        "font-awesome-logo-full",
        '\u{f2b4}',
        "\u{f2b4}",
    );
    /// `fa-regular fa-frown`.
    pub const FROWN: Icon = Icon::new(Style::Regular, "frown", '\u{f119}', "\u{f119}");
    /// `fa-regular fa-frown-open`.
    pub const FROWN_OPEN: Icon = Icon::new(Style::Regular, "frown-open", '\u{f57a}', "\u{f57a}");
    /// `fa-regular fa-futbol`.
    pub const FUTBOL: Icon = Icon::new(Style::Regular, "futbol", '\u{f1e3}', "\u{f1e3}");
    /// `fa-regular fa-futbol-ball`.
    pub const FUTBOL_BALL: Icon = Icon::new(Style::Regular, "futbol-ball", '\u{f1e3}', "\u{f1e3}");
    /// `fa-regular fa-gem`.
    pub const GEM: Icon = Icon::new(Style::Regular, "gem", '\u{f3a5}', "\u{f3a5}");
    /// `fa-regular fa-grimace`.
    pub const GRIMACE: Icon = Icon::new(Style::Regular, "grimace", '\u{f57f}', "\u{f57f}");
    /// `fa-regular fa-grin`.
    pub const GRIN: Icon = Icon::new(Style::Regular, "grin", '\u{f580}', "\u{f580}");
    /// `fa-regular fa-grin-alt`.
    pub const GRIN_ALT: Icon = Icon::new(Style::Regular, "grin-alt", '\u{f581}', "\u{f581}");
    /// `fa-regular fa-grin-beam`.
    pub const GRIN_BEAM: Icon = Icon::new(Style::Regular, "grin-beam", '\u{f582}', "\u{f582}");
    /// `fa-regular fa-grin-beam-sweat`.
    pub const GRIN_BEAM_SWEAT: Icon =
        Icon::new(Style::Regular, "grin-beam-sweat", '\u{f583}', "\u{f583}");
    /// `fa-regular fa-grin-hearts`.
    pub const GRIN_HEARTS: Icon = Icon::new(Style::Regular, "grin-hearts", '\u{f584}', "\u{f584}");
    /// `fa-regular fa-grin-squint`.
    pub const GRIN_SQUINT: Icon = Icon::new(Style::Regular, "grin-squint", '\u{f585}', "\u{f585}");
    /// `fa-regular fa-grin-squint-tears`.
    pub const GRIN_SQUINT_TEARS: Icon =
        Icon::new(Style::Regular, "grin-squint-tears", '\u{f586}', "\u{f586}");
    /// `fa-regular fa-grin-stars`.
    pub const GRIN_STARS: Icon = Icon::new(Style::Regular, "grin-stars", '\u{f587}', "\u{f587}");
    /// `fa-regular fa-grin-tears`.
    pub const GRIN_TEARS: Icon = Icon::new(Style::Regular, "grin-tears", '\u{f588}', "\u{f588}");
    /// `fa-regular fa-grin-tongue`.
    pub const GRIN_TONGUE: Icon = Icon::new(Style::Regular, "grin-tongue", '\u{f589}', "\u{f589}");
    /// `fa-regular fa-grin-tongue-squint`.
    pub const GRIN_TONGUE_SQUINT: Icon =
        Icon::new(Style::Regular, "grin-tongue-squint", '\u{f58a}', "\u{f58a}");
    /// `fa-regular fa-grin-tongue-wink`.
    pub const GRIN_TONGUE_WINK: Icon =
        Icon::new(Style::Regular, "grin-tongue-wink", '\u{f58b}', "\u{f58b}");
    /// `fa-regular fa-grin-wink`.
    pub const GRIN_WINK: Icon = Icon::new(Style::Regular, "grin-wink", '\u{f58c}', "\u{f58c}");
    /// `fa-regular fa-hand`.
    pub const HAND: Icon = Icon::new(Style::Regular, "hand", '\u{f256}', "\u{f256}");
    /// `fa-regular fa-hand-back-fist`.
    pub const HAND_BACK_FIST: Icon =
        Icon::new(Style::Regular, "hand-back-fist", '\u{f255}', "\u{f255}");
    /// `fa-regular fa-hand-lizard`.
    pub const HAND_LIZARD: Icon = Icon::new(Style::Regular, "hand-lizard", '\u{f258}', "\u{f258}");
    /// `fa-regular fa-hand-paper`.
    pub const HAND_PAPER: Icon = Icon::new(Style::Regular, "hand-paper", '\u{f256}', "\u{f256}");
    /// `fa-regular fa-hand-peace`.
    pub const HAND_PEACE: Icon = Icon::new(Style::Regular, "hand-peace", '\u{f25b}', "\u{f25b}");
    /// `fa-regular fa-hand-point-down`.
    pub const HAND_POINT_DOWN: Icon =
        Icon::new(Style::Regular, "hand-point-down", '\u{f0a7}', "\u{f0a7}");
    /// `fa-regular fa-hand-point-left`.
    pub const HAND_POINT_LEFT: Icon =
        Icon::new(Style::Regular, "hand-point-left", '\u{f0a5}', "\u{f0a5}");
    /// `fa-regular fa-hand-point-right`.
    pub const HAND_POINT_RIGHT: Icon =
        Icon::new(Style::Regular, "hand-point-right", '\u{f0a4}', "\u{f0a4}");
    /// `fa-regular fa-hand-point-up`.
    pub const HAND_POINT_UP: Icon =
        Icon::new(Style::Regular, "hand-point-up", '\u{f0a6}', "\u{f0a6}");
    /// `fa-regular fa-hand-pointer`.
    pub const HAND_POINTER: Icon =
        Icon::new(Style::Regular, "hand-pointer", '\u{f25a}', "\u{f25a}");
    /// `fa-regular fa-hand-rock`.
    pub const HAND_ROCK: Icon = Icon::new(Style::Regular, "hand-rock", '\u{f255}', "\u{f255}");
    /// `fa-regular fa-hand-scissors`.
    pub const HAND_SCISSORS: Icon =
        Icon::new(Style::Regular, "hand-scissors", '\u{f257}', "\u{f257}");
    /// `fa-regular fa-hand-spock`.
    pub const HAND_SPOCK: Icon = Icon::new(Style::Regular, "hand-spock", '\u{f259}', "\u{f259}");
    /// `fa-regular fa-handshake`.
    pub const HANDSHAKE: Icon = Icon::new(Style::Regular, "handshake", '\u{f2b5}', "\u{f2b5}");
    /// `fa-regular fa-handshake-alt`.
    pub const HANDSHAKE_ALT: Icon =
        Icon::new(Style::Regular, "handshake-alt", '\u{f2b5}', "\u{f2b5}");
    /// `fa-regular fa-handshake-simple`.
    pub const HANDSHAKE_SIMPLE: Icon =
        Icon::new(Style::Regular, "handshake-simple", '\u{f2b5}', "\u{f2b5}");
    /// `fa-regular fa-hard-drive`.
    pub const HARD_DRIVE: Icon = Icon::new(Style::Regular, "hard-drive", '\u{f0a0}', "\u{f0a0}");
    /// `fa-regular fa-hdd`.
    pub const HDD: Icon = Icon::new(Style::Regular, "hdd", '\u{f0a0}', "\u{f0a0}");
    /// `fa-regular fa-headphones`.
    pub const HEADPHONES: Icon = Icon::new(Style::Regular, "headphones", '\u{f025}', "\u{f025}");
    /// `fa-regular fa-headphones-alt`.
    pub const HEADPHONES_ALT: Icon =
        Icon::new(Style::Regular, "headphones-alt", '\u{f025}', "\u{f025}");
    /// `fa-regular fa-headphones-simple`.
    pub const HEADPHONES_SIMPLE: Icon =
        Icon::new(Style::Regular, "headphones-simple", '\u{f025}', "\u{f025}");
    /// `fa-regular fa-heart`.
    pub const HEART: Icon = Icon::new(Style::Regular, "heart", '\u{f004}', "\u{f004}");
    /// `fa-regular fa-home`.
    pub const HOME: Icon = Icon::new(Style::Regular, "home", '\u{f015}', "\u{f015}");
    /// `fa-regular fa-home-alt`.
    pub const HOME_ALT: Icon = Icon::new(Style::Regular, "home-alt", '\u{f015}', "\u{f015}");
    /// `fa-regular fa-home-lg-alt`.
    pub const HOME_LG_ALT: Icon = Icon::new(Style::Regular, "home-lg-alt", '\u{f015}', "\u{f015}");
    /// `fa-regular fa-hospital`.
    pub const HOSPITAL: Icon = Icon::new(Style::Regular, "hospital", '\u{f0f8}', "\u{f0f8}");
    /// `fa-regular fa-hospital-alt`.
    pub const HOSPITAL_ALT: Icon =
        Icon::new(Style::Regular, "hospital-alt", '\u{f0f8}', "\u{f0f8}");
    /// `fa-regular fa-hospital-wide`.
    pub const HOSPITAL_WIDE: Icon =
        Icon::new(Style::Regular, "hospital-wide", '\u{f0f8}', "\u{f0f8}");
    /// `fa-regular fa-hourglass`.
    pub const HOURGLASS: Icon = Icon::new(Style::Regular, "hourglass", '\u{f254}', "\u{f254}");
    /// `fa-regular fa-hourglass-2`.
    pub const HOURGLASS_2: Icon = Icon::new(Style::Regular, "hourglass-2", '\u{f252}', "\u{f252}");
    /// `fa-regular fa-hourglass-empty`.
    pub const HOURGLASS_EMPTY: Icon =
        Icon::new(Style::Regular, "hourglass-empty", '\u{f254}', "\u{f254}");
    /// `fa-regular fa-hourglass-half`.
    pub const HOURGLASS_HALF: Icon =
        Icon::new(Style::Regular, "hourglass-half", '\u{f252}', "\u{f252}");
    /// `fa-regular fa-house`.
    pub const HOUSE: Icon = Icon::new(Style::Regular, "house", '\u{f015}', "\u{f015}");
    /// `fa-regular fa-id-badge`.
    pub const ID_BADGE: Icon = Icon::new(Style::Regular, "id-badge", '\u{f2c1}', "\u{f2c1}");
    /// `fa-regular fa-id-card`.
    pub const ID_CARD: Icon = Icon::new(Style::Regular, "id-card", '\u{f2c2}', "\u{f2c2}");
    /// `fa-regular fa-image`.
    pub const IMAGE: Icon = Icon::new(Style::Regular, "image", '\u{f03e}', "\u{f03e}");
    /// `fa-regular fa-images`.
    pub const IMAGES: Icon = Icon::new(Style::Regular, "images", '\u{f302}', "\u{f302}");
    /// `fa-regular fa-keyboard`.
    pub const KEYBOARD: Icon = Icon::new(Style::Regular, "keyboard", '\u{f11c}', "\u{f11c}");
    /// `fa-regular fa-kiss`.
    pub const KISS: Icon = Icon::new(Style::Regular, "kiss", '\u{f596}', "\u{f596}");
    /// `fa-regular fa-kiss-beam`.
    pub const KISS_BEAM: Icon = Icon::new(Style::Regular, "kiss-beam", '\u{f597}', "\u{f597}");
    /// `fa-regular fa-kiss-wink-heart`.
    pub const KISS_WINK_HEART: Icon =
        Icon::new(Style::Regular, "kiss-wink-heart", '\u{f598}', "\u{f598}");
    /// `fa-regular fa-laugh`.
    pub const LAUGH: Icon = Icon::new(Style::Regular, "laugh", '\u{f599}', "\u{f599}");
    /// `fa-regular fa-laugh-beam`.
    pub const LAUGH_BEAM: Icon = Icon::new(Style::Regular, "laugh-beam", '\u{f59a}', "\u{f59a}");
    /// `fa-regular fa-laugh-squint`.
    pub const LAUGH_SQUINT: Icon =
        Icon::new(Style::Regular, "laugh-squint", '\u{f59b}', "\u{f59b}");
    /// `fa-regular fa-laugh-wink`.
    pub const LAUGH_WINK: Icon = Icon::new(Style::Regular, "laugh-wink", '\u{f59c}', "\u{f59c}");
    /// `fa-regular fa-lemon`.
    pub const LEMON: Icon = Icon::new(Style::Regular, "lemon", '\u{f094}', "\u{f094}");
    /// `fa-regular fa-life-ring`.
    pub const LIFE_RING: Icon = Icon::new(Style::Regular, "life-ring", '\u{f1cd}', "\u{f1cd}");
    /// `fa-regular fa-lightbulb`.
    pub const LIGHTBULB: Icon = Icon::new(Style::Regular, "lightbulb", '\u{f0eb}', "\u{f0eb}");
    /// `fa-regular fa-list-alt`.
    pub const LIST_ALT: Icon = Icon::new(Style::Regular, "list-alt", '\u{f022}', "\u{f022}");
    /// `fa-regular fa-map`.
    pub const MAP: Icon = Icon::new(Style::Regular, "map", '\u{f279}', "\u{f279}");
    /// `fa-regular fa-meh`.
    pub const MEH: Icon = Icon::new(Style::Regular, "meh", '\u{f11a}', "\u{f11a}");
    /// `fa-regular fa-meh-blank`.
    pub const MEH_BLANK: Icon = Icon::new(Style::Regular, "meh-blank", '\u{f5a4}', "\u{f5a4}");
    /// `fa-regular fa-meh-rolling-eyes`.
    pub const MEH_ROLLING_EYES: Icon =
        Icon::new(Style::Regular, "meh-rolling-eyes", '\u{f5a5}', "\u{f5a5}");
    /// `fa-regular fa-message`.
    pub const MESSAGE: Icon = Icon::new(Style::Regular, "message", '\u{f27a}', "\u{f27a}");
    /// `fa-regular fa-minus-square`.
    pub const MINUS_SQUARE: Icon =
        Icon::new(Style::Regular, "minus-square", '\u{f146}', "\u{f146}");
    /// `fa-regular fa-money-bill-1`.
    pub const MONEY_BILL_1: Icon =
        Icon::new(Style::Regular, "money-bill-1", '\u{f3d1}', "\u{f3d1}");
    /// `fa-regular fa-money-bill-alt`.
    pub const MONEY_BILL_ALT: Icon =
        Icon::new(Style::Regular, "money-bill-alt", '\u{f3d1}', "\u{f3d1}");
    /// `fa-regular fa-moon`.
    pub const MOON: Icon = Icon::new(Style::Regular, "moon", '\u{f186}', "\u{f186}");
    /// `fa-regular fa-newspaper`.
    pub const NEWSPAPER: Icon = Icon::new(Style::Regular, "newspaper", '\u{f1ea}', "\u{f1ea}");
    /// `fa-regular fa-note-sticky`.
    pub const NOTE_STICKY: Icon = Icon::new(Style::Regular, "note-sticky", '\u{f249}', "\u{f249}");
    /// `fa-regular fa-object-group`.
    pub const OBJECT_GROUP: Icon =
        Icon::new(Style::Regular, "object-group", '\u{f247}', "\u{f247}");
    /// `fa-regular fa-object-ungroup`.
    pub const OBJECT_UNGROUP: Icon =
        Icon::new(Style::Regular, "object-ungroup", '\u{f248}', "\u{f248}");
    /// `fa-regular fa-paper-plane`.
    pub const PAPER_PLANE: Icon = Icon::new(Style::Regular, "paper-plane", '\u{f1d8}', "\u{f1d8}");
    /// `fa-regular fa-paste`.
    pub const PASTE: Icon = Icon::new(Style::Regular, "paste", '\u{f0ea}', "\u{f0ea}");
    /// `fa-regular fa-pause-circle`.
    pub const PAUSE_CIRCLE: Icon =
        Icon::new(Style::Regular, "pause-circle", '\u{f28b}', "\u{f28b}");
    /// `fa-regular fa-pen-to-square`.
    pub const PEN_TO_SQUARE: Icon =
        Icon::new(Style::Regular, "pen-to-square", '\u{f044}', "\u{f044}");
    /// `fa-regular fa-play-circle`.
    pub const PLAY_CIRCLE: Icon = Icon::new(Style::Regular, "play-circle", '\u{f144}', "\u{f144}");
    /// `fa-regular fa-plus-square`.
    pub const PLUS_SQUARE: Icon = Icon::new(Style::Regular, "plus-square", '\u{f0fe}', "\u{f0fe}");
    /// `fa-regular fa-question-circle`.
    pub const QUESTION_CIRCLE: Icon =
        Icon::new(Style::Regular, "question-circle", '\u{f059}', "\u{f059}");
    /// `fa-regular fa-rectangle-list`.
    pub const RECTANGLE_LIST: Icon =
        Icon::new(Style::Regular, "rectangle-list", '\u{f022}', "\u{f022}");
    /// `fa-regular fa-rectangle-times`.
    pub const RECTANGLE_TIMES: Icon =
        Icon::new(Style::Regular, "rectangle-times", '\u{f410}', "\u{f410}");
    /// `fa-regular fa-rectangle-xmark`.
    pub const RECTANGLE_XMARK: Icon =
        Icon::new(Style::Regular, "rectangle-xmark", '\u{f410}', "\u{f410}");
    /// `fa-regular fa-registered`.
    pub const REGISTERED: Icon = Icon::new(Style::Regular, "registered", '\u{f25d}', "\u{f25d}");
    /// `fa-regular fa-sad-cry`.
    pub const SAD_CRY: Icon = Icon::new(Style::Regular, "sad-cry", '\u{f5b3}', "\u{f5b3}");
    /// `fa-regular fa-sad-tear`.
    pub const SAD_TEAR: Icon = Icon::new(Style::Regular, "sad-tear", '\u{f5b4}', "\u{f5b4}");
    /// `fa-regular fa-save`.
    pub const SAVE: Icon = Icon::new(Style::Regular, "save", '\u{f0c7}', "\u{f0c7}");
    /// `fa-regular fa-share-from-square`.
    pub const SHARE_FROM_SQUARE: Icon =
        Icon::new(Style::Regular, "share-from-square", '\u{f14d}', "\u{f14d}");
    /// `fa-regular fa-share-square`.
    pub const SHARE_SQUARE: Icon =
        Icon::new(Style::Regular, "share-square", '\u{f14d}', "\u{f14d}");
    /// `fa-regular fa-smile`.
    pub const SMILE: Icon = Icon::new(Style::Regular, "smile", '\u{f118}', "\u{f118}");
    /// `fa-regular fa-smile-beam`.
    pub const SMILE_BEAM: Icon = Icon::new(Style::Regular, "smile-beam", '\u{f5b8}', "\u{f5b8}");
    /// `fa-regular fa-smile-wink`.
    pub const SMILE_WINK: Icon = Icon::new(Style::Regular, "smile-wink", '\u{f4da}', "\u{f4da}");
    /// `fa-regular fa-snowflake`.
    pub const SNOWFLAKE: Icon = Icon::new(Style::Regular, "snowflake", '\u{f2dc}', "\u{f2dc}");
    /// `fa-regular fa-soccer-ball`.
    pub const SOCCER_BALL: Icon = Icon::new(Style::Regular, "soccer-ball", '\u{f1e3}', "\u{f1e3}");
    /// `fa-regular fa-square`.
    pub const SQUARE: Icon = Icon::new(Style::Regular, "square", '\u{f0c8}', "\u{f0c8}");
    /// `fa-regular fa-square-caret-down`.
    pub const SQUARE_CARET_DOWN: Icon =
        Icon::new(Style::Regular, "square-caret-down", '\u{f150}', "\u{f150}");
    /// `fa-regular fa-square-caret-left`.
    pub const SQUARE_CARET_LEFT: Icon =
        Icon::new(Style::Regular, "square-caret-left", '\u{f191}', "\u{f191}");
    /// `fa-regular fa-square-caret-right`.
    pub const SQUARE_CARET_RIGHT: Icon =
        Icon::new(Style::Regular, "square-caret-right", '\u{f152}', "\u{f152}");
    /// `fa-regular fa-square-caret-up`.
    pub const SQUARE_CARET_UP: Icon =
        Icon::new(Style::Regular, "square-caret-up", '\u{f151}', "\u{f151}");
    /// `fa-regular fa-square-check`.
    pub const SQUARE_CHECK: Icon =
        Icon::new(Style::Regular, "square-check", '\u{f14a}', "\u{f14a}");
    /// `fa-regular fa-square-full`.
    pub const SQUARE_FULL: Icon = Icon::new(Style::Regular, "square-full", '\u{f45c}', "\u{f45c}");
    /// `fa-regular fa-square-minus`.
    pub const SQUARE_MINUS: Icon =
        Icon::new(Style::Regular, "square-minus", '\u{f146}', "\u{f146}");
    /// `fa-regular fa-square-plus`.
    pub const SQUARE_PLUS: Icon = Icon::new(Style::Regular, "square-plus", '\u{f0fe}', "\u{f0fe}");
    /// `fa-regular fa-star`.
    pub const STAR: Icon = Icon::new(Style::Regular, "star", '\u{f005}', "\u{f005}");
    /// `fa-regular fa-star-half`.
    pub const STAR_HALF: Icon = Icon::new(Style::Regular, "star-half", '\u{f089}', "\u{f089}");
    /// `fa-regular fa-star-half-alt`.
    pub const STAR_HALF_ALT: Icon =
        Icon::new(Style::Regular, "star-half-alt", '\u{f5c0}', "\u{f5c0}");
    /// `fa-regular fa-star-half-stroke`.
    pub const STAR_HALF_STROKE: Icon =
        Icon::new(Style::Regular, "star-half-stroke", '\u{f5c0}', "\u{f5c0}");
    /// `fa-regular fa-sticky-note`.
    pub const STICKY_NOTE: Icon = Icon::new(Style::Regular, "sticky-note", '\u{f249}', "\u{f249}");
    /// `fa-regular fa-stop-circle`.
    pub const STOP_CIRCLE: Icon = Icon::new(Style::Regular, "stop-circle", '\u{f28d}', "\u{f28d}");
    /// `fa-regular fa-sun`.
    pub const SUN: Icon = Icon::new(Style::Regular, "sun", '\u{f185}', "\u{f185}");
    /// `fa-regular fa-surprise`.
    pub const SURPRISE: Icon = Icon::new(Style::Regular, "surprise", '\u{f5c2}', "\u{f5c2}");
    /// `fa-regular fa-thumbs-down`.
    pub const THUMBS_DOWN: Icon = Icon::new(Style::Regular, "thumbs-down", '\u{f165}', "\u{f165}");
    /// `fa-regular fa-thumbs-up`.
    pub const THUMBS_UP: Icon = Icon::new(Style::Regular, "thumbs-up", '\u{f164}', "\u{f164}");
    /// `fa-regular fa-times-circle`.
    pub const TIMES_CIRCLE: Icon =
        Icon::new(Style::Regular, "times-circle", '\u{f057}', "\u{f057}");
    /// `fa-regular fa-times-rectangle`.
    pub const TIMES_RECTANGLE: Icon =
        Icon::new(Style::Regular, "times-rectangle", '\u{f410}', "\u{f410}");
    /// `fa-regular fa-tired`.
    pub const TIRED: Icon = Icon::new(Style::Regular, "tired", '\u{f5c8}', "\u{f5c8}");
    /// `fa-regular fa-trash-alt`.
    pub const TRASH_ALT: Icon = Icon::new(Style::Regular, "trash-alt", '\u{f2ed}', "\u{f2ed}");
    /// `fa-regular fa-trash-can`.
    pub const TRASH_CAN: Icon = Icon::new(Style::Regular, "trash-can", '\u{f2ed}', "\u{f2ed}");
    /// `fa-regular fa-truck`.
    pub const TRUCK: Icon = Icon::new(Style::Regular, "truck", '\u{f0d1}', "\u{f0d1}");
    /// `fa-regular fa-user`.
    pub const USER: Icon = Icon::new(Style::Regular, "user", '\u{f007}', "\u{f007}");
    /// `fa-regular fa-user-alt`.
    pub const USER_ALT: Icon = Icon::new(Style::Regular, "user-alt", '\u{f007}', "\u{f007}");
    /// `fa-regular fa-user-circle`.
    pub const USER_CIRCLE: Icon = Icon::new(Style::Regular, "user-circle", '\u{f2bd}', "\u{f2bd}");
    /// `fa-regular fa-user-large`.
    pub const USER_LARGE: Icon = Icon::new(Style::Regular, "user-large", '\u{f007}', "\u{f007}");
    /// `fa-regular fa-vcard`.
    pub const VCARD: Icon = Icon::new(Style::Regular, "vcard", '\u{f2bb}', "\u{f2bb}");
    /// `fa-regular fa-window-close`.
    pub const WINDOW_CLOSE: Icon =
        Icon::new(Style::Regular, "window-close", '\u{f410}', "\u{f410}");
    /// `fa-regular fa-window-maximize`.
    pub const WINDOW_MAXIMIZE: Icon =
        Icon::new(Style::Regular, "window-maximize", '\u{f2d0}', "\u{f2d0}");
    /// `fa-regular fa-window-minimize`.
    pub const WINDOW_MINIMIZE: Icon =
        Icon::new(Style::Regular, "window-minimize", '\u{f2d1}', "\u{f2d1}");
    /// `fa-regular fa-window-restore`.
    pub const WINDOW_RESTORE: Icon =
        Icon::new(Style::Regular, "window-restore", '\u{f2d2}', "\u{f2d2}");
    /// `fa-regular fa-xmark-circle`.
    pub const XMARK_CIRCLE: Icon =
        Icon::new(Style::Regular, "xmark-circle", '\u{f057}', "\u{f057}");

    /// Todos os ícones `fa-regular`, em ordem alfabética do nome.
    pub static ALL: [Icon; 273] = [
        ADDRESS_BOOK,
        ADDRESS_CARD,
        ALARM_CLOCK,
        ANGRY,
        ARROW_ALT_CIRCLE_DOWN,
        ARROW_ALT_CIRCLE_LEFT,
        ARROW_ALT_CIRCLE_RIGHT,
        ARROW_ALT_CIRCLE_UP,
        BAR_CHART,
        BELL,
        BELL_SLASH,
        BOOKMARK,
        BUILDING,
        CALENDAR,
        CALENDAR_ALT,
        CALENDAR_CHECK,
        CALENDAR_DAYS,
        CALENDAR_MINUS,
        CALENDAR_PLUS,
        CALENDAR_TIMES,
        CALENDAR_XMARK,
        CAMERA,
        CAMERA_ALT,
        CARET_SQUARE_DOWN,
        CARET_SQUARE_LEFT,
        CARET_SQUARE_RIGHT,
        CARET_SQUARE_UP,
        CHART_BAR,
        CHECK_CIRCLE,
        CHECK_SQUARE,
        CHESS_BISHOP,
        CHESS_KING,
        CHESS_KNIGHT,
        CHESS_PAWN,
        CHESS_QUEEN,
        CHESS_ROOK,
        CIRCLE,
        CIRCLE_CHECK,
        CIRCLE_DOT,
        CIRCLE_DOWN,
        CIRCLE_LEFT,
        CIRCLE_PAUSE,
        CIRCLE_PLAY,
        CIRCLE_QUESTION,
        CIRCLE_RIGHT,
        CIRCLE_STOP,
        CIRCLE_UP,
        CIRCLE_USER,
        CIRCLE_XMARK,
        CLIPBOARD,
        CLOCK,
        CLOCK_FOUR,
        CLONE,
        CLOSED_CAPTIONING,
        CLOUD,
        COMMENT,
        COMMENT_ALT,
        COMMENT_DOTS,
        COMMENTING,
        COMMENTS,
        COMPASS,
        CONTACT_BOOK,
        CONTACT_CARD,
        COPY,
        COPYRIGHT,
        CREDIT_CARD,
        CREDIT_CARD_ALT,
        DIZZY,
        DOT_CIRCLE,
        DRIVERS_LICENSE,
        EDIT,
        ENVELOPE,
        ENVELOPE_OPEN,
        EYE,
        EYE_SLASH,
        FACE_ANGRY,
        FACE_DIZZY,
        FACE_FLUSHED,
        FACE_FROWN,
        FACE_FROWN_OPEN,
        FACE_GRIMACE,
        FACE_GRIN,
        FACE_GRIN_BEAM,
        FACE_GRIN_BEAM_SWEAT,
        FACE_GRIN_HEARTS,
        FACE_GRIN_SQUINT,
        FACE_GRIN_SQUINT_TEARS,
        FACE_GRIN_STARS,
        FACE_GRIN_TEARS,
        FACE_GRIN_TONGUE,
        FACE_GRIN_TONGUE_SQUINT,
        FACE_GRIN_TONGUE_WINK,
        FACE_GRIN_WIDE,
        FACE_GRIN_WINK,
        FACE_KISS,
        FACE_KISS_BEAM,
        FACE_KISS_WINK_HEART,
        FACE_LAUGH,
        FACE_LAUGH_BEAM,
        FACE_LAUGH_SQUINT,
        FACE_LAUGH_WINK,
        FACE_MEH,
        FACE_MEH_BLANK,
        FACE_ROLLING_EYES,
        FACE_SAD_CRY,
        FACE_SAD_TEAR,
        FACE_SMILE,
        FACE_SMILE_BEAM,
        FACE_SMILE_WINK,
        FACE_SURPRISE,
        FACE_TIRED,
        FILE,
        FILE_ALT,
        FILE_ARCHIVE,
        FILE_AUDIO,
        FILE_CLIPBOARD,
        FILE_CODE,
        FILE_EXCEL,
        FILE_IMAGE,
        FILE_LINES,
        FILE_PDF,
        FILE_POWERPOINT,
        FILE_TEXT,
        FILE_VIDEO,
        FILE_WORD,
        FILE_ZIPPER,
        FLAG,
        FLOPPY_DISK,
        FLUSHED,
        FOLDER,
        FOLDER_BLANK,
        FOLDER_CLOSED,
        FOLDER_OPEN,
        FONT_AWESOME,
        FONT_AWESOME_FLAG,
        FONT_AWESOME_LOGO_FULL,
        FROWN,
        FROWN_OPEN,
        FUTBOL,
        FUTBOL_BALL,
        GEM,
        GRIMACE,
        GRIN,
        GRIN_ALT,
        GRIN_BEAM,
        GRIN_BEAM_SWEAT,
        GRIN_HEARTS,
        GRIN_SQUINT,
        GRIN_SQUINT_TEARS,
        GRIN_STARS,
        GRIN_TEARS,
        GRIN_TONGUE,
        GRIN_TONGUE_SQUINT,
        GRIN_TONGUE_WINK,
        GRIN_WINK,
        HAND,
        HAND_BACK_FIST,
        HAND_LIZARD,
        HAND_PAPER,
        HAND_PEACE,
        HAND_POINT_DOWN,
        HAND_POINT_LEFT,
        HAND_POINT_RIGHT,
        HAND_POINT_UP,
        HAND_POINTER,
        HAND_ROCK,
        HAND_SCISSORS,
        HAND_SPOCK,
        HANDSHAKE,
        HANDSHAKE_ALT,
        HANDSHAKE_SIMPLE,
        HARD_DRIVE,
        HDD,
        HEADPHONES,
        HEADPHONES_ALT,
        HEADPHONES_SIMPLE,
        HEART,
        HOME,
        HOME_ALT,
        HOME_LG_ALT,
        HOSPITAL,
        HOSPITAL_ALT,
        HOSPITAL_WIDE,
        HOURGLASS,
        HOURGLASS_2,
        HOURGLASS_EMPTY,
        HOURGLASS_HALF,
        HOUSE,
        ID_BADGE,
        ID_CARD,
        IMAGE,
        IMAGES,
        KEYBOARD,
        KISS,
        KISS_BEAM,
        KISS_WINK_HEART,
        LAUGH,
        LAUGH_BEAM,
        LAUGH_SQUINT,
        LAUGH_WINK,
        LEMON,
        LIFE_RING,
        LIGHTBULB,
        LIST_ALT,
        MAP,
        MEH,
        MEH_BLANK,
        MEH_ROLLING_EYES,
        MESSAGE,
        MINUS_SQUARE,
        MONEY_BILL_1,
        MONEY_BILL_ALT,
        MOON,
        NEWSPAPER,
        NOTE_STICKY,
        OBJECT_GROUP,
        OBJECT_UNGROUP,
        PAPER_PLANE,
        PASTE,
        PAUSE_CIRCLE,
        PEN_TO_SQUARE,
        PLAY_CIRCLE,
        PLUS_SQUARE,
        QUESTION_CIRCLE,
        RECTANGLE_LIST,
        RECTANGLE_TIMES,
        RECTANGLE_XMARK,
        REGISTERED,
        SAD_CRY,
        SAD_TEAR,
        SAVE,
        SHARE_FROM_SQUARE,
        SHARE_SQUARE,
        SMILE,
        SMILE_BEAM,
        SMILE_WINK,
        SNOWFLAKE,
        SOCCER_BALL,
        SQUARE,
        SQUARE_CARET_DOWN,
        SQUARE_CARET_LEFT,
        SQUARE_CARET_RIGHT,
        SQUARE_CARET_UP,
        SQUARE_CHECK,
        SQUARE_FULL,
        SQUARE_MINUS,
        SQUARE_PLUS,
        STAR,
        STAR_HALF,
        STAR_HALF_ALT,
        STAR_HALF_STROKE,
        STICKY_NOTE,
        STOP_CIRCLE,
        SUN,
        SURPRISE,
        THUMBS_DOWN,
        THUMBS_UP,
        TIMES_CIRCLE,
        TIMES_RECTANGLE,
        TIRED,
        TRASH_ALT,
        TRASH_CAN,
        TRUCK,
        USER,
        USER_ALT,
        USER_CIRCLE,
        USER_LARGE,
        VCARD,
        WINDOW_CLOSE,
        WINDOW_MAXIMIZE,
        WINDOW_MINIMIZE,
        WINDOW_RESTORE,
        XMARK_CIRCLE,
    ];
}

/// Os ícones `fa-brands`: 609.
pub mod brands {
    use super::{Icon, Style};

    /// `fa-brands fa-11ty`.
    pub const _11TY: Icon = Icon::new(Style::Brands, "11ty", '\u{e7d6}', "\u{e7d6}");
    /// `fa-brands fa-42-group`.
    pub const _42_GROUP: Icon = Icon::new(Style::Brands, "42-group", '\u{e080}', "\u{e080}");
    /// `fa-brands fa-500px`.
    pub const _500PX: Icon = Icon::new(Style::Brands, "500px", '\u{f26e}', "\u{f26e}");
    /// `fa-brands fa-a11y-project`.
    pub const A11Y_PROJECT: Icon = Icon::new(Style::Brands, "a11y-project", '\u{e8c2}', "\u{e8c2}");
    /// `fa-brands fa-accessible-icon`.
    pub const ACCESSIBLE_ICON: Icon =
        Icon::new(Style::Brands, "accessible-icon", '\u{f368}', "\u{f368}");
    /// `fa-brands fa-accusoft`.
    pub const ACCUSOFT: Icon = Icon::new(Style::Brands, "accusoft", '\u{f369}', "\u{f369}");
    /// `fa-brands fa-adn`.
    pub const ADN: Icon = Icon::new(Style::Brands, "adn", '\u{f170}', "\u{f170}");
    /// `fa-brands fa-adversal`.
    pub const ADVERSAL: Icon = Icon::new(Style::Brands, "adversal", '\u{f36a}', "\u{f36a}");
    /// `fa-brands fa-affiliatetheme`.
    pub const AFFILIATETHEME: Icon =
        Icon::new(Style::Brands, "affiliatetheme", '\u{f36b}', "\u{f36b}");
    /// `fa-brands fa-airbnb`.
    pub const AIRBNB: Icon = Icon::new(Style::Brands, "airbnb", '\u{f834}', "\u{f834}");
    /// `fa-brands fa-algolia`.
    pub const ALGOLIA: Icon = Icon::new(Style::Brands, "algolia", '\u{f36c}', "\u{f36c}");
    /// `fa-brands fa-alipay`.
    pub const ALIPAY: Icon = Icon::new(Style::Brands, "alipay", '\u{f642}', "\u{f642}");
    /// `fa-brands fa-amazon`.
    pub const AMAZON: Icon = Icon::new(Style::Brands, "amazon", '\u{f270}', "\u{f270}");
    /// `fa-brands fa-amazon-pay`.
    pub const AMAZON_PAY: Icon = Icon::new(Style::Brands, "amazon-pay", '\u{f42c}', "\u{f42c}");
    /// `fa-brands fa-amilia`.
    pub const AMILIA: Icon = Icon::new(Style::Brands, "amilia", '\u{f36d}', "\u{f36d}");
    /// `fa-brands fa-android`.
    pub const ANDROID: Icon = Icon::new(Style::Brands, "android", '\u{f17b}', "\u{f17b}");
    /// `fa-brands fa-angellist`.
    pub const ANGELLIST: Icon = Icon::new(Style::Brands, "angellist", '\u{f209}', "\u{f209}");
    /// `fa-brands fa-angrycreative`.
    pub const ANGRYCREATIVE: Icon =
        Icon::new(Style::Brands, "angrycreative", '\u{f36e}', "\u{f36e}");
    /// `fa-brands fa-angular`.
    pub const ANGULAR: Icon = Icon::new(Style::Brands, "angular", '\u{f420}', "\u{f420}");
    /// `fa-brands fa-app-store`.
    pub const APP_STORE: Icon = Icon::new(Style::Brands, "app-store", '\u{f36f}', "\u{f36f}");
    /// `fa-brands fa-app-store-ios`.
    pub const APP_STORE_IOS: Icon =
        Icon::new(Style::Brands, "app-store-ios", '\u{f370}', "\u{f370}");
    /// `fa-brands fa-apper`.
    pub const APPER: Icon = Icon::new(Style::Brands, "apper", '\u{f371}', "\u{f371}");
    /// `fa-brands fa-apple`.
    pub const APPLE: Icon = Icon::new(Style::Brands, "apple", '\u{f179}', "\u{f179}");
    /// `fa-brands fa-apple-pay`.
    pub const APPLE_PAY: Icon = Icon::new(Style::Brands, "apple-pay", '\u{f415}', "\u{f415}");
    /// `fa-brands fa-arch-linux`.
    pub const ARCH_LINUX: Icon = Icon::new(Style::Brands, "arch-linux", '\u{e867}', "\u{e867}");
    /// `fa-brands fa-artstation`.
    pub const ARTSTATION: Icon = Icon::new(Style::Brands, "artstation", '\u{f77a}', "\u{f77a}");
    /// `fa-brands fa-asymmetrik`.
    pub const ASYMMETRIK: Icon = Icon::new(Style::Brands, "asymmetrik", '\u{f372}', "\u{f372}");
    /// `fa-brands fa-atlassian`.
    pub const ATLASSIAN: Icon = Icon::new(Style::Brands, "atlassian", '\u{f77b}', "\u{f77b}");
    /// `fa-brands fa-audible`.
    pub const AUDIBLE: Icon = Icon::new(Style::Brands, "audible", '\u{f373}', "\u{f373}");
    /// `fa-brands fa-autoprefixer`.
    pub const AUTOPREFIXER: Icon = Icon::new(Style::Brands, "autoprefixer", '\u{f41c}', "\u{f41c}");
    /// `fa-brands fa-avianex`.
    pub const AVIANEX: Icon = Icon::new(Style::Brands, "avianex", '\u{f374}', "\u{f374}");
    /// `fa-brands fa-aviato`.
    pub const AVIATO: Icon = Icon::new(Style::Brands, "aviato", '\u{f421}', "\u{f421}");
    /// `fa-brands fa-aws`.
    pub const AWS: Icon = Icon::new(Style::Brands, "aws", '\u{f375}', "\u{f375}");
    /// `fa-brands fa-bandcamp`.
    pub const BANDCAMP: Icon = Icon::new(Style::Brands, "bandcamp", '\u{f2d5}', "\u{f2d5}");
    /// `fa-brands fa-battle-net`.
    pub const BATTLE_NET: Icon = Icon::new(Style::Brands, "battle-net", '\u{f835}', "\u{f835}");
    /// `fa-brands fa-behance`.
    pub const BEHANCE: Icon = Icon::new(Style::Brands, "behance", '\u{f1b4}', "\u{f1b4}");
    /// `fa-brands fa-behance-square`.
    pub const BEHANCE_SQUARE: Icon =
        Icon::new(Style::Brands, "behance-square", '\u{f1b5}', "\u{f1b5}");
    /// `fa-brands fa-bgg`.
    pub const BGG: Icon = Icon::new(Style::Brands, "bgg", '\u{e855}', "\u{e855}");
    /// `fa-brands fa-bilibili`.
    pub const BILIBILI: Icon = Icon::new(Style::Brands, "bilibili", '\u{e3d9}', "\u{e3d9}");
    /// `fa-brands fa-bimobject`.
    pub const BIMOBJECT: Icon = Icon::new(Style::Brands, "bimobject", '\u{f378}', "\u{f378}");
    /// `fa-brands fa-bitbucket`.
    pub const BITBUCKET: Icon = Icon::new(Style::Brands, "bitbucket", '\u{f171}', "\u{f171}");
    /// `fa-brands fa-bitcoin`.
    pub const BITCOIN: Icon = Icon::new(Style::Brands, "bitcoin", '\u{f379}', "\u{f379}");
    /// `fa-brands fa-bity`.
    pub const BITY: Icon = Icon::new(Style::Brands, "bity", '\u{f37a}', "\u{f37a}");
    /// `fa-brands fa-black-tie`.
    pub const BLACK_TIE: Icon = Icon::new(Style::Brands, "black-tie", '\u{f27e}', "\u{f27e}");
    /// `fa-brands fa-blackberry`.
    pub const BLACKBERRY: Icon = Icon::new(Style::Brands, "blackberry", '\u{f37b}', "\u{f37b}");
    /// `fa-brands fa-blogger`.
    pub const BLOGGER: Icon = Icon::new(Style::Brands, "blogger", '\u{f37c}', "\u{f37c}");
    /// `fa-brands fa-blogger-b`.
    pub const BLOGGER_B: Icon = Icon::new(Style::Brands, "blogger-b", '\u{f37d}', "\u{f37d}");
    /// `fa-brands fa-bluesky`.
    pub const BLUESKY: Icon = Icon::new(Style::Brands, "bluesky", '\u{e671}', "\u{e671}");
    /// `fa-brands fa-bluetooth`.
    pub const BLUETOOTH: Icon = Icon::new(Style::Brands, "bluetooth", '\u{f293}', "\u{f293}");
    /// `fa-brands fa-bluetooth-b`.
    pub const BLUETOOTH_B: Icon = Icon::new(Style::Brands, "bluetooth-b", '\u{f294}', "\u{f294}");
    /// `fa-brands fa-board-game-geek`.
    pub const BOARD_GAME_GEEK: Icon =
        Icon::new(Style::Brands, "board-game-geek", '\u{e855}', "\u{e855}");
    /// `fa-brands fa-bootstrap`.
    pub const BOOTSTRAP: Icon = Icon::new(Style::Brands, "bootstrap", '\u{f836}', "\u{f836}");
    /// `fa-brands fa-bots`.
    pub const BOTS: Icon = Icon::new(Style::Brands, "bots", '\u{e340}', "\u{e340}");
    /// `fa-brands fa-brave`.
    pub const BRAVE: Icon = Icon::new(Style::Brands, "brave", '\u{e63c}', "\u{e63c}");
    /// `fa-brands fa-brave-reverse`.
    pub const BRAVE_REVERSE: Icon =
        Icon::new(Style::Brands, "brave-reverse", '\u{e63d}', "\u{e63d}");
    /// `fa-brands fa-btc`.
    pub const BTC: Icon = Icon::new(Style::Brands, "btc", '\u{f15a}', "\u{f15a}");
    /// `fa-brands fa-buffer`.
    pub const BUFFER: Icon = Icon::new(Style::Brands, "buffer", '\u{f837}', "\u{f837}");
    /// `fa-brands fa-build-awesome`.
    pub const BUILD_AWESOME: Icon =
        Icon::new(Style::Brands, "build-awesome", '\u{e8ac}', "\u{e8ac}");
    /// `fa-brands fa-buromobelexperte`.
    pub const BUROMOBELEXPERTE: Icon =
        Icon::new(Style::Brands, "buromobelexperte", '\u{f37f}', "\u{f37f}");
    /// `fa-brands fa-buy-n-large`.
    pub const BUY_N_LARGE: Icon = Icon::new(Style::Brands, "buy-n-large", '\u{f8a6}', "\u{f8a6}");
    /// `fa-brands fa-buysellads`.
    pub const BUYSELLADS: Icon = Icon::new(Style::Brands, "buysellads", '\u{f20d}', "\u{f20d}");
    /// `fa-brands fa-canadian-maple-leaf`.
    pub const CANADIAN_MAPLE_LEAF: Icon =
        Icon::new(Style::Brands, "canadian-maple-leaf", '\u{f785}', "\u{f785}");
    /// `fa-brands fa-cash-app`.
    pub const CASH_APP: Icon = Icon::new(Style::Brands, "cash-app", '\u{e7d4}', "\u{e7d4}");
    /// `fa-brands fa-cc-amazon-pay`.
    pub const CC_AMAZON_PAY: Icon =
        Icon::new(Style::Brands, "cc-amazon-pay", '\u{f42d}', "\u{f42d}");
    /// `fa-brands fa-cc-amex`.
    pub const CC_AMEX: Icon = Icon::new(Style::Brands, "cc-amex", '\u{f1f3}', "\u{f1f3}");
    /// `fa-brands fa-cc-apple-pay`.
    pub const CC_APPLE_PAY: Icon = Icon::new(Style::Brands, "cc-apple-pay", '\u{f416}', "\u{f416}");
    /// `fa-brands fa-cc-diners-club`.
    pub const CC_DINERS_CLUB: Icon =
        Icon::new(Style::Brands, "cc-diners-club", '\u{f24c}', "\u{f24c}");
    /// `fa-brands fa-cc-discover`.
    pub const CC_DISCOVER: Icon = Icon::new(Style::Brands, "cc-discover", '\u{f1f2}', "\u{f1f2}");
    /// `fa-brands fa-cc-jcb`.
    pub const CC_JCB: Icon = Icon::new(Style::Brands, "cc-jcb", '\u{f24b}', "\u{f24b}");
    /// `fa-brands fa-cc-mastercard`.
    pub const CC_MASTERCARD: Icon =
        Icon::new(Style::Brands, "cc-mastercard", '\u{f1f1}', "\u{f1f1}");
    /// `fa-brands fa-cc-paypal`.
    pub const CC_PAYPAL: Icon = Icon::new(Style::Brands, "cc-paypal", '\u{f1f4}', "\u{f1f4}");
    /// `fa-brands fa-cc-stripe`.
    pub const CC_STRIPE: Icon = Icon::new(Style::Brands, "cc-stripe", '\u{f1f5}', "\u{f1f5}");
    /// `fa-brands fa-cc-visa`.
    pub const CC_VISA: Icon = Icon::new(Style::Brands, "cc-visa", '\u{f1f0}', "\u{f1f0}");
    /// `fa-brands fa-centercode`.
    pub const CENTERCODE: Icon = Icon::new(Style::Brands, "centercode", '\u{f380}', "\u{f380}");
    /// `fa-brands fa-centos`.
    pub const CENTOS: Icon = Icon::new(Style::Brands, "centos", '\u{f789}', "\u{f789}");
    /// `fa-brands fa-chrome`.
    pub const CHROME: Icon = Icon::new(Style::Brands, "chrome", '\u{f268}', "\u{f268}");
    /// `fa-brands fa-chromecast`.
    pub const CHROMECAST: Icon = Icon::new(Style::Brands, "chromecast", '\u{f838}', "\u{f838}");
    /// `fa-brands fa-circle-zulip`.
    pub const CIRCLE_ZULIP: Icon = Icon::new(Style::Brands, "circle-zulip", '\u{e851}', "\u{e851}");
    /// `fa-brands fa-claude`.
    pub const CLAUDE: Icon = Icon::new(Style::Brands, "claude", '\u{e861}', "\u{e861}");
    /// `fa-brands fa-cloudflare`.
    pub const CLOUDFLARE: Icon = Icon::new(Style::Brands, "cloudflare", '\u{e07d}', "\u{e07d}");
    /// `fa-brands fa-cloudscale`.
    pub const CLOUDSCALE: Icon = Icon::new(Style::Brands, "cloudscale", '\u{f383}', "\u{f383}");
    /// `fa-brands fa-cloudsmith`.
    pub const CLOUDSMITH: Icon = Icon::new(Style::Brands, "cloudsmith", '\u{f384}', "\u{f384}");
    /// `fa-brands fa-cloudversify`.
    pub const CLOUDVERSIFY: Icon = Icon::new(Style::Brands, "cloudversify", '\u{f385}', "\u{f385}");
    /// `fa-brands fa-cmplid`.
    pub const CMPLID: Icon = Icon::new(Style::Brands, "cmplid", '\u{e360}', "\u{e360}");
    /// `fa-brands fa-codeberg`.
    pub const CODEBERG: Icon = Icon::new(Style::Brands, "codeberg", '\u{e8ad}', "\u{e8ad}");
    /// `fa-brands fa-codepen`.
    pub const CODEPEN: Icon = Icon::new(Style::Brands, "codepen", '\u{f1cb}', "\u{f1cb}");
    /// `fa-brands fa-codiepie`.
    pub const CODIEPIE: Icon = Icon::new(Style::Brands, "codiepie", '\u{f284}', "\u{f284}");
    /// `fa-brands fa-confluence`.
    pub const CONFLUENCE: Icon = Icon::new(Style::Brands, "confluence", '\u{f78d}', "\u{f78d}");
    /// `fa-brands fa-connectdevelop`.
    pub const CONNECTDEVELOP: Icon =
        Icon::new(Style::Brands, "connectdevelop", '\u{f20e}', "\u{f20e}");
    /// `fa-brands fa-contao`.
    pub const CONTAO: Icon = Icon::new(Style::Brands, "contao", '\u{f26d}', "\u{f26d}");
    /// `fa-brands fa-copilot`.
    pub const COPILOT: Icon = Icon::new(Style::Brands, "copilot", '\u{e8c7}', "\u{e8c7}");
    /// `fa-brands fa-cotton-bureau`.
    pub const COTTON_BUREAU: Icon =
        Icon::new(Style::Brands, "cotton-bureau", '\u{f89e}', "\u{f89e}");
    /// `fa-brands fa-cpanel`.
    pub const CPANEL: Icon = Icon::new(Style::Brands, "cpanel", '\u{f388}', "\u{f388}");
    /// `fa-brands fa-creative-commons`.
    pub const CREATIVE_COMMONS: Icon =
        Icon::new(Style::Brands, "creative-commons", '\u{f25e}', "\u{f25e}");
    /// `fa-brands fa-creative-commons-by`.
    pub const CREATIVE_COMMONS_BY: Icon =
        Icon::new(Style::Brands, "creative-commons-by", '\u{f4e7}', "\u{f4e7}");
    /// `fa-brands fa-creative-commons-nc`.
    pub const CREATIVE_COMMONS_NC: Icon =
        Icon::new(Style::Brands, "creative-commons-nc", '\u{f4e8}', "\u{f4e8}");
    /// `fa-brands fa-creative-commons-nc-eu`.
    pub const CREATIVE_COMMONS_NC_EU: Icon = Icon::new(
        Style::Brands,
        "creative-commons-nc-eu",
        '\u{f4e9}',
        "\u{f4e9}",
    );
    /// `fa-brands fa-creative-commons-nc-jp`.
    pub const CREATIVE_COMMONS_NC_JP: Icon = Icon::new(
        Style::Brands,
        "creative-commons-nc-jp",
        '\u{f4ea}',
        "\u{f4ea}",
    );
    /// `fa-brands fa-creative-commons-nd`.
    pub const CREATIVE_COMMONS_ND: Icon =
        Icon::new(Style::Brands, "creative-commons-nd", '\u{f4eb}', "\u{f4eb}");
    /// `fa-brands fa-creative-commons-pd`.
    pub const CREATIVE_COMMONS_PD: Icon =
        Icon::new(Style::Brands, "creative-commons-pd", '\u{f4ec}', "\u{f4ec}");
    /// `fa-brands fa-creative-commons-pd-alt`.
    pub const CREATIVE_COMMONS_PD_ALT: Icon = Icon::new(
        Style::Brands,
        "creative-commons-pd-alt",
        '\u{f4ed}',
        "\u{f4ed}",
    );
    /// `fa-brands fa-creative-commons-remix`.
    pub const CREATIVE_COMMONS_REMIX: Icon = Icon::new(
        Style::Brands,
        "creative-commons-remix",
        '\u{f4ee}',
        "\u{f4ee}",
    );
    /// `fa-brands fa-creative-commons-sa`.
    pub const CREATIVE_COMMONS_SA: Icon =
        Icon::new(Style::Brands, "creative-commons-sa", '\u{f4ef}', "\u{f4ef}");
    /// `fa-brands fa-creative-commons-sampling`.
    pub const CREATIVE_COMMONS_SAMPLING: Icon = Icon::new(
        Style::Brands,
        "creative-commons-sampling",
        '\u{f4f0}',
        "\u{f4f0}",
    );
    /// `fa-brands fa-creative-commons-sampling-plus`.
    pub const CREATIVE_COMMONS_SAMPLING_PLUS: Icon = Icon::new(
        Style::Brands,
        "creative-commons-sampling-plus",
        '\u{f4f1}',
        "\u{f4f1}",
    );
    /// `fa-brands fa-creative-commons-share`.
    pub const CREATIVE_COMMONS_SHARE: Icon = Icon::new(
        Style::Brands,
        "creative-commons-share",
        '\u{f4f2}',
        "\u{f4f2}",
    );
    /// `fa-brands fa-creative-commons-zero`.
    pub const CREATIVE_COMMONS_ZERO: Icon = Icon::new(
        Style::Brands,
        "creative-commons-zero",
        '\u{f4f3}',
        "\u{f4f3}",
    );
    /// `fa-brands fa-critical-role`.
    pub const CRITICAL_ROLE: Icon =
        Icon::new(Style::Brands, "critical-role", '\u{f6c9}', "\u{f6c9}");
    /// `fa-brands fa-css`.
    pub const CSS: Icon = Icon::new(Style::Brands, "css", '\u{e6a2}', "\u{e6a2}");
    /// `fa-brands fa-css3`.
    pub const CSS3: Icon = Icon::new(Style::Brands, "css3", '\u{f13c}', "\u{f13c}");
    /// `fa-brands fa-css3-alt`.
    pub const CSS3_ALT: Icon = Icon::new(Style::Brands, "css3-alt", '\u{f38b}', "\u{f38b}");
    /// `fa-brands fa-cuttlefish`.
    pub const CUTTLEFISH: Icon = Icon::new(Style::Brands, "cuttlefish", '\u{f38c}', "\u{f38c}");
    /// `fa-brands fa-d-and-d`.
    pub const D_AND_D: Icon = Icon::new(Style::Brands, "d-and-d", '\u{f38d}', "\u{f38d}");
    /// `fa-brands fa-d-and-d-beyond`.
    pub const D_AND_D_BEYOND: Icon =
        Icon::new(Style::Brands, "d-and-d-beyond", '\u{f6ca}', "\u{f6ca}");
    /// `fa-brands fa-dailymotion`.
    pub const DAILYMOTION: Icon = Icon::new(Style::Brands, "dailymotion", '\u{e052}', "\u{e052}");
    /// `fa-brands fa-dart-lang`.
    pub const DART_LANG: Icon = Icon::new(Style::Brands, "dart-lang", '\u{e693}', "\u{e693}");
    /// `fa-brands fa-dashcube`.
    pub const DASHCUBE: Icon = Icon::new(Style::Brands, "dashcube", '\u{f210}', "\u{f210}");
    /// `fa-brands fa-debian`.
    pub const DEBIAN: Icon = Icon::new(Style::Brands, "debian", '\u{e60b}', "\u{e60b}");
    /// `fa-brands fa-deezer`.
    pub const DEEZER: Icon = Icon::new(Style::Brands, "deezer", '\u{e077}', "\u{e077}");
    /// `fa-brands fa-delicious`.
    pub const DELICIOUS: Icon = Icon::new(Style::Brands, "delicious", '\u{f1a5}', "\u{f1a5}");
    /// `fa-brands fa-deploydog`.
    pub const DEPLOYDOG: Icon = Icon::new(Style::Brands, "deploydog", '\u{f38e}', "\u{f38e}");
    /// `fa-brands fa-deskpro`.
    pub const DESKPRO: Icon = Icon::new(Style::Brands, "deskpro", '\u{f38f}', "\u{f38f}");
    /// `fa-brands fa-dev`.
    pub const DEV: Icon = Icon::new(Style::Brands, "dev", '\u{f6cc}', "\u{f6cc}");
    /// `fa-brands fa-deviantart`.
    pub const DEVIANTART: Icon = Icon::new(Style::Brands, "deviantart", '\u{f1bd}', "\u{f1bd}");
    /// `fa-brands fa-devpost`.
    pub const DEVPOST: Icon = Icon::new(Style::Brands, "devpost", '\u{e8ae}', "\u{e8ae}");
    /// `fa-brands fa-dhl`.
    pub const DHL: Icon = Icon::new(Style::Brands, "dhl", '\u{f790}', "\u{f790}");
    /// `fa-brands fa-diaspora`.
    pub const DIASPORA: Icon = Icon::new(Style::Brands, "diaspora", '\u{f791}', "\u{f791}");
    /// `fa-brands fa-digg`.
    pub const DIGG: Icon = Icon::new(Style::Brands, "digg", '\u{f1a6}', "\u{f1a6}");
    /// `fa-brands fa-digital-ocean`.
    pub const DIGITAL_OCEAN: Icon =
        Icon::new(Style::Brands, "digital-ocean", '\u{f391}', "\u{f391}");
    /// `fa-brands fa-discord`.
    pub const DISCORD: Icon = Icon::new(Style::Brands, "discord", '\u{f392}', "\u{f392}");
    /// `fa-brands fa-discourse`.
    pub const DISCOURSE: Icon = Icon::new(Style::Brands, "discourse", '\u{f393}', "\u{f393}");
    /// `fa-brands fa-disqus`.
    pub const DISQUS: Icon = Icon::new(Style::Brands, "disqus", '\u{e7d5}', "\u{e7d5}");
    /// `fa-brands fa-dochub`.
    pub const DOCHUB: Icon = Icon::new(Style::Brands, "dochub", '\u{f394}', "\u{f394}");
    /// `fa-brands fa-docker`.
    pub const DOCKER: Icon = Icon::new(Style::Brands, "docker", '\u{f395}', "\u{f395}");
    /// `fa-brands fa-dolibarr`.
    pub const DOLIBARR: Icon = Icon::new(Style::Brands, "dolibarr", '\u{e8bf}', "\u{e8bf}");
    /// `fa-brands fa-draft2digital`.
    pub const DRAFT2DIGITAL: Icon =
        Icon::new(Style::Brands, "draft2digital", '\u{f396}', "\u{f396}");
    /// `fa-brands fa-dribbble`.
    pub const DRIBBBLE: Icon = Icon::new(Style::Brands, "dribbble", '\u{f17d}', "\u{f17d}");
    /// `fa-brands fa-dribbble-square`.
    pub const DRIBBBLE_SQUARE: Icon =
        Icon::new(Style::Brands, "dribbble-square", '\u{f397}', "\u{f397}");
    /// `fa-brands fa-dropbox`.
    pub const DROPBOX: Icon = Icon::new(Style::Brands, "dropbox", '\u{f16b}', "\u{f16b}");
    /// `fa-brands fa-drupal`.
    pub const DRUPAL: Icon = Icon::new(Style::Brands, "drupal", '\u{f1a9}', "\u{f1a9}");
    /// `fa-brands fa-duolingo`.
    pub const DUOLINGO: Icon = Icon::new(Style::Brands, "duolingo", '\u{e812}', "\u{e812}");
    /// `fa-brands fa-dyalog`.
    pub const DYALOG: Icon = Icon::new(Style::Brands, "dyalog", '\u{f399}', "\u{f399}");
    /// `fa-brands fa-earlybirds`.
    pub const EARLYBIRDS: Icon = Icon::new(Style::Brands, "earlybirds", '\u{f39a}', "\u{f39a}");
    /// `fa-brands fa-ebay`.
    pub const EBAY: Icon = Icon::new(Style::Brands, "ebay", '\u{f4f4}', "\u{f4f4}");
    /// `fa-brands fa-edge`.
    pub const EDGE: Icon = Icon::new(Style::Brands, "edge", '\u{f282}', "\u{f282}");
    /// `fa-brands fa-edge-legacy`.
    pub const EDGE_LEGACY: Icon = Icon::new(Style::Brands, "edge-legacy", '\u{e078}', "\u{e078}");
    /// `fa-brands fa-elementor`.
    pub const ELEMENTOR: Icon = Icon::new(Style::Brands, "elementor", '\u{f430}', "\u{f430}");
    /// `fa-brands fa-eleventy`.
    pub const ELEVENTY: Icon = Icon::new(Style::Brands, "eleventy", '\u{e7d6}', "\u{e7d6}");
    /// `fa-brands fa-ello`.
    pub const ELLO: Icon = Icon::new(Style::Brands, "ello", '\u{f5f1}', "\u{f5f1}");
    /// `fa-brands fa-ember`.
    pub const EMBER: Icon = Icon::new(Style::Brands, "ember", '\u{f423}', "\u{f423}");
    /// `fa-brands fa-empire`.
    pub const EMPIRE: Icon = Icon::new(Style::Brands, "empire", '\u{f1d1}', "\u{f1d1}");
    /// `fa-brands fa-envira`.
    pub const ENVIRA: Icon = Icon::new(Style::Brands, "envira", '\u{f299}', "\u{f299}");
    /// `fa-brands fa-erlang`.
    pub const ERLANG: Icon = Icon::new(Style::Brands, "erlang", '\u{f39d}', "\u{f39d}");
    /// `fa-brands fa-ethereum`.
    pub const ETHEREUM: Icon = Icon::new(Style::Brands, "ethereum", '\u{f42e}', "\u{f42e}");
    /// `fa-brands fa-etsy`.
    pub const ETSY: Icon = Icon::new(Style::Brands, "etsy", '\u{f2d7}', "\u{f2d7}");
    /// `fa-brands fa-evernote`.
    pub const EVERNOTE: Icon = Icon::new(Style::Brands, "evernote", '\u{f839}', "\u{f839}");
    /// `fa-brands fa-expeditedssl`.
    pub const EXPEDITEDSSL: Icon = Icon::new(Style::Brands, "expeditedssl", '\u{f23e}', "\u{f23e}");
    /// `fa-brands fa-facebook`.
    pub const FACEBOOK: Icon = Icon::new(Style::Brands, "facebook", '\u{f09a}', "\u{f09a}");
    /// `fa-brands fa-facebook-f`.
    pub const FACEBOOK_F: Icon = Icon::new(Style::Brands, "facebook-f", '\u{f39e}', "\u{f39e}");
    /// `fa-brands fa-facebook-messenger`.
    pub const FACEBOOK_MESSENGER: Icon =
        Icon::new(Style::Brands, "facebook-messenger", '\u{f39f}', "\u{f39f}");
    /// `fa-brands fa-facebook-square`.
    pub const FACEBOOK_SQUARE: Icon =
        Icon::new(Style::Brands, "facebook-square", '\u{f082}', "\u{f082}");
    /// `fa-brands fa-fantasy-flight-games`.
    pub const FANTASY_FLIGHT_GAMES: Icon = Icon::new(
        Style::Brands,
        "fantasy-flight-games",
        '\u{f6dc}',
        "\u{f6dc}",
    );
    /// `fa-brands fa-fedex`.
    pub const FEDEX: Icon = Icon::new(Style::Brands, "fedex", '\u{f797}', "\u{f797}");
    /// `fa-brands fa-fediverse`.
    pub const FEDIVERSE: Icon = Icon::new(Style::Brands, "fediverse", '\u{e865}', "\u{e865}");
    /// `fa-brands fa-fedora`.
    pub const FEDORA: Icon = Icon::new(Style::Brands, "fedora", '\u{f798}', "\u{f798}");
    /// `fa-brands fa-figma`.
    pub const FIGMA: Icon = Icon::new(Style::Brands, "figma", '\u{f799}', "\u{f799}");
    /// `fa-brands fa-files-pinwheel`.
    pub const FILES_PINWHEEL: Icon =
        Icon::new(Style::Brands, "files-pinwheel", '\u{e69f}', "\u{e69f}");
    /// `fa-brands fa-firefox`.
    pub const FIREFOX: Icon = Icon::new(Style::Brands, "firefox", '\u{f269}', "\u{f269}");
    /// `fa-brands fa-firefox-browser`.
    pub const FIREFOX_BROWSER: Icon =
        Icon::new(Style::Brands, "firefox-browser", '\u{e007}', "\u{e007}");
    /// `fa-brands fa-first-order`.
    pub const FIRST_ORDER: Icon = Icon::new(Style::Brands, "first-order", '\u{f2b0}', "\u{f2b0}");
    /// `fa-brands fa-first-order-alt`.
    pub const FIRST_ORDER_ALT: Icon =
        Icon::new(Style::Brands, "first-order-alt", '\u{f50a}', "\u{f50a}");
    /// `fa-brands fa-firstdraft`.
    pub const FIRSTDRAFT: Icon = Icon::new(Style::Brands, "firstdraft", '\u{f3a1}', "\u{f3a1}");
    /// `fa-brands fa-flickr`.
    pub const FLICKR: Icon = Icon::new(Style::Brands, "flickr", '\u{f16e}', "\u{f16e}");
    /// `fa-brands fa-flipboard`.
    pub const FLIPBOARD: Icon = Icon::new(Style::Brands, "flipboard", '\u{f44d}', "\u{f44d}");
    /// `fa-brands fa-flutter`.
    pub const FLUTTER: Icon = Icon::new(Style::Brands, "flutter", '\u{e694}', "\u{e694}");
    /// `fa-brands fa-fly`.
    pub const FLY: Icon = Icon::new(Style::Brands, "fly", '\u{f417}', "\u{f417}");
    /// `fa-brands fa-font-awesome`.
    pub const FONT_AWESOME: Icon = Icon::new(Style::Brands, "font-awesome", '\u{f2b4}', "\u{f2b4}");
    /// `fa-brands fa-font-awesome-alt`.
    pub const FONT_AWESOME_ALT: Icon =
        Icon::new(Style::Brands, "font-awesome-alt", '\u{f35c}', "\u{f35c}");
    /// `fa-brands fa-font-awesome-flag`.
    pub const FONT_AWESOME_FLAG: Icon =
        Icon::new(Style::Brands, "font-awesome-flag", '\u{f2b4}', "\u{f2b4}");
    /// `fa-brands fa-font-awesome-logo-full`.
    pub const FONT_AWESOME_LOGO_FULL: Icon = Icon::new(
        Style::Brands,
        "font-awesome-logo-full",
        '\u{f2b4}',
        "\u{f2b4}",
    );
    /// `fa-brands fa-fonticons`.
    pub const FONTICONS: Icon = Icon::new(Style::Brands, "fonticons", '\u{f280}', "\u{f280}");
    /// `fa-brands fa-fonticons-fi`.
    pub const FONTICONS_FI: Icon = Icon::new(Style::Brands, "fonticons-fi", '\u{f3a2}', "\u{f3a2}");
    /// `fa-brands fa-forgejo`.
    pub const FORGEJO: Icon = Icon::new(Style::Brands, "forgejo", '\u{e860}', "\u{e860}");
    /// `fa-brands fa-fort-awesome`.
    pub const FORT_AWESOME: Icon = Icon::new(Style::Brands, "fort-awesome", '\u{f286}', "\u{f286}");
    /// `fa-brands fa-fort-awesome-alt`.
    pub const FORT_AWESOME_ALT: Icon =
        Icon::new(Style::Brands, "fort-awesome-alt", '\u{f3a3}', "\u{f3a3}");
    /// `fa-brands fa-forumbee`.
    pub const FORUMBEE: Icon = Icon::new(Style::Brands, "forumbee", '\u{f211}', "\u{f211}");
    /// `fa-brands fa-foursquare`.
    pub const FOURSQUARE: Icon = Icon::new(Style::Brands, "foursquare", '\u{f180}', "\u{f180}");
    /// `fa-brands fa-free-code-camp`.
    pub const FREE_CODE_CAMP: Icon =
        Icon::new(Style::Brands, "free-code-camp", '\u{f2c5}', "\u{f2c5}");
    /// `fa-brands fa-freebsd`.
    pub const FREEBSD: Icon = Icon::new(Style::Brands, "freebsd", '\u{f3a4}', "\u{f3a4}");
    /// `fa-brands fa-fulcrum`.
    pub const FULCRUM: Icon = Icon::new(Style::Brands, "fulcrum", '\u{f50b}', "\u{f50b}");
    /// `fa-brands fa-galactic-republic`.
    pub const GALACTIC_REPUBLIC: Icon =
        Icon::new(Style::Brands, "galactic-republic", '\u{f50c}', "\u{f50c}");
    /// `fa-brands fa-galactic-senate`.
    pub const GALACTIC_SENATE: Icon =
        Icon::new(Style::Brands, "galactic-senate", '\u{f50d}', "\u{f50d}");
    /// `fa-brands fa-get-pocket`.
    pub const GET_POCKET: Icon = Icon::new(Style::Brands, "get-pocket", '\u{f265}', "\u{f265}");
    /// `fa-brands fa-gg`.
    pub const GG: Icon = Icon::new(Style::Brands, "gg", '\u{f260}', "\u{f260}");
    /// `fa-brands fa-gg-circle`.
    pub const GG_CIRCLE: Icon = Icon::new(Style::Brands, "gg-circle", '\u{f261}', "\u{f261}");
    /// `fa-brands fa-git`.
    pub const GIT: Icon = Icon::new(Style::Brands, "git", '\u{f1d3}', "\u{f1d3}");
    /// `fa-brands fa-git-alt`.
    pub const GIT_ALT: Icon = Icon::new(Style::Brands, "git-alt", '\u{f841}', "\u{f841}");
    /// `fa-brands fa-git-square`.
    pub const GIT_SQUARE: Icon = Icon::new(Style::Brands, "git-square", '\u{f1d2}', "\u{f1d2}");
    /// `fa-brands fa-gitee`.
    pub const GITEE: Icon = Icon::new(Style::Brands, "gitee", '\u{e863}', "\u{e863}");
    /// `fa-brands fa-github`.
    pub const GITHUB: Icon = Icon::new(Style::Brands, "github", '\u{f09b}', "\u{f09b}");
    /// `fa-brands fa-github-alt`.
    pub const GITHUB_ALT: Icon = Icon::new(Style::Brands, "github-alt", '\u{f113}', "\u{f113}");
    /// `fa-brands fa-github-square`.
    pub const GITHUB_SQUARE: Icon =
        Icon::new(Style::Brands, "github-square", '\u{f092}', "\u{f092}");
    /// `fa-brands fa-gitkraken`.
    pub const GITKRAKEN: Icon = Icon::new(Style::Brands, "gitkraken", '\u{f3a6}', "\u{f3a6}");
    /// `fa-brands fa-gitlab`.
    pub const GITLAB: Icon = Icon::new(Style::Brands, "gitlab", '\u{f296}', "\u{f296}");
    /// `fa-brands fa-gitlab-square`.
    pub const GITLAB_SQUARE: Icon =
        Icon::new(Style::Brands, "gitlab-square", '\u{e5ae}', "\u{e5ae}");
    /// `fa-brands fa-gitter`.
    pub const GITTER: Icon = Icon::new(Style::Brands, "gitter", '\u{f426}', "\u{f426}");
    /// `fa-brands fa-glide`.
    pub const GLIDE: Icon = Icon::new(Style::Brands, "glide", '\u{f2a5}', "\u{f2a5}");
    /// `fa-brands fa-glide-g`.
    pub const GLIDE_G: Icon = Icon::new(Style::Brands, "glide-g", '\u{f2a6}', "\u{f2a6}");
    /// `fa-brands fa-globaleaks`.
    pub const GLOBALEAKS: Icon = Icon::new(Style::Brands, "globaleaks", '\u{e85d}', "\u{e85d}");
    /// `fa-brands fa-gofore`.
    pub const GOFORE: Icon = Icon::new(Style::Brands, "gofore", '\u{f3a7}', "\u{f3a7}");
    /// `fa-brands fa-golang`.
    pub const GOLANG: Icon = Icon::new(Style::Brands, "golang", '\u{e40f}', "\u{e40f}");
    /// `fa-brands fa-goodreads`.
    pub const GOODREADS: Icon = Icon::new(Style::Brands, "goodreads", '\u{f3a8}', "\u{f3a8}");
    /// `fa-brands fa-goodreads-g`.
    pub const GOODREADS_G: Icon = Icon::new(Style::Brands, "goodreads-g", '\u{f3a9}', "\u{f3a9}");
    /// `fa-brands fa-google`.
    pub const GOOGLE: Icon = Icon::new(Style::Brands, "google", '\u{f1a0}', "\u{f1a0}");
    /// `fa-brands fa-google-drive`.
    pub const GOOGLE_DRIVE: Icon = Icon::new(Style::Brands, "google-drive", '\u{f3aa}', "\u{f3aa}");
    /// `fa-brands fa-google-pay`.
    pub const GOOGLE_PAY: Icon = Icon::new(Style::Brands, "google-pay", '\u{e079}', "\u{e079}");
    /// `fa-brands fa-google-play`.
    pub const GOOGLE_PLAY: Icon = Icon::new(Style::Brands, "google-play", '\u{f3ab}', "\u{f3ab}");
    /// `fa-brands fa-google-plus`.
    pub const GOOGLE_PLUS: Icon = Icon::new(Style::Brands, "google-plus", '\u{f2b3}', "\u{f2b3}");
    /// `fa-brands fa-google-plus-g`.
    pub const GOOGLE_PLUS_G: Icon =
        Icon::new(Style::Brands, "google-plus-g", '\u{f0d5}', "\u{f0d5}");
    /// `fa-brands fa-google-plus-square`.
    pub const GOOGLE_PLUS_SQUARE: Icon =
        Icon::new(Style::Brands, "google-plus-square", '\u{f0d4}', "\u{f0d4}");
    /// `fa-brands fa-google-scholar`.
    pub const GOOGLE_SCHOLAR: Icon =
        Icon::new(Style::Brands, "google-scholar", '\u{e63b}', "\u{e63b}");
    /// `fa-brands fa-google-wallet`.
    pub const GOOGLE_WALLET: Icon =
        Icon::new(Style::Brands, "google-wallet", '\u{f1ee}', "\u{f1ee}");
    /// `fa-brands fa-gratipay`.
    pub const GRATIPAY: Icon = Icon::new(Style::Brands, "gratipay", '\u{f184}', "\u{f184}");
    /// `fa-brands fa-grav`.
    pub const GRAV: Icon = Icon::new(Style::Brands, "grav", '\u{f2d6}', "\u{f2d6}");
    /// `fa-brands fa-gripfire`.
    pub const GRIPFIRE: Icon = Icon::new(Style::Brands, "gripfire", '\u{f3ac}', "\u{f3ac}");
    /// `fa-brands fa-grunt`.
    pub const GRUNT: Icon = Icon::new(Style::Brands, "grunt", '\u{f3ad}', "\u{f3ad}");
    /// `fa-brands fa-guilded`.
    pub const GUILDED: Icon = Icon::new(Style::Brands, "guilded", '\u{e07e}', "\u{e07e}");
    /// `fa-brands fa-gulp`.
    pub const GULP: Icon = Icon::new(Style::Brands, "gulp", '\u{f3ae}', "\u{f3ae}");
    /// `fa-brands fa-hacker-news`.
    pub const HACKER_NEWS: Icon = Icon::new(Style::Brands, "hacker-news", '\u{f1d4}', "\u{f1d4}");
    /// `fa-brands fa-hacker-news-square`.
    pub const HACKER_NEWS_SQUARE: Icon =
        Icon::new(Style::Brands, "hacker-news-square", '\u{f3af}', "\u{f3af}");
    /// `fa-brands fa-hackerrank`.
    pub const HACKERRANK: Icon = Icon::new(Style::Brands, "hackerrank", '\u{f5f7}', "\u{f5f7}");
    /// `fa-brands fa-hashnode`.
    pub const HASHNODE: Icon = Icon::new(Style::Brands, "hashnode", '\u{e499}', "\u{e499}");
    /// `fa-brands fa-hips`.
    pub const HIPS: Icon = Icon::new(Style::Brands, "hips", '\u{f452}', "\u{f452}");
    /// `fa-brands fa-hire-a-helper`.
    pub const HIRE_A_HELPER: Icon =
        Icon::new(Style::Brands, "hire-a-helper", '\u{f3b0}', "\u{f3b0}");
    /// `fa-brands fa-hive`.
    pub const HIVE: Icon = Icon::new(Style::Brands, "hive", '\u{e07f}', "\u{e07f}");
    /// `fa-brands fa-hooli`.
    pub const HOOLI: Icon = Icon::new(Style::Brands, "hooli", '\u{f427}', "\u{f427}");
    /// `fa-brands fa-hornbill`.
    pub const HORNBILL: Icon = Icon::new(Style::Brands, "hornbill", '\u{f592}', "\u{f592}");
    /// `fa-brands fa-hotjar`.
    pub const HOTJAR: Icon = Icon::new(Style::Brands, "hotjar", '\u{f3b1}', "\u{f3b1}");
    /// `fa-brands fa-houzz`.
    pub const HOUZZ: Icon = Icon::new(Style::Brands, "houzz", '\u{f27c}', "\u{f27c}");
    /// `fa-brands fa-html5`.
    pub const HTML5: Icon = Icon::new(Style::Brands, "html5", '\u{f13b}', "\u{f13b}");
    /// `fa-brands fa-hubspot`.
    pub const HUBSPOT: Icon = Icon::new(Style::Brands, "hubspot", '\u{f3b2}', "\u{f3b2}");
    /// `fa-brands fa-hugging-face`.
    pub const HUGGING_FACE: Icon = Icon::new(Style::Brands, "hugging-face", '\u{e869}', "\u{e869}");
    /// `fa-brands fa-ideal`.
    pub const IDEAL: Icon = Icon::new(Style::Brands, "ideal", '\u{e013}', "\u{e013}");
    /// `fa-brands fa-imdb`.
    pub const IMDB: Icon = Icon::new(Style::Brands, "imdb", '\u{f2d8}', "\u{f2d8}");
    /// `fa-brands fa-innosoft`.
    pub const INNOSOFT: Icon = Icon::new(Style::Brands, "innosoft", '\u{e080}', "\u{e080}");
    /// `fa-brands fa-instagram`.
    pub const INSTAGRAM: Icon = Icon::new(Style::Brands, "instagram", '\u{f16d}', "\u{f16d}");
    /// `fa-brands fa-instagram-square`.
    pub const INSTAGRAM_SQUARE: Icon =
        Icon::new(Style::Brands, "instagram-square", '\u{e055}', "\u{e055}");
    /// `fa-brands fa-instalod`.
    pub const INSTALOD: Icon = Icon::new(Style::Brands, "instalod", '\u{e081}', "\u{e081}");
    /// `fa-brands fa-intercom`.
    pub const INTERCOM: Icon = Icon::new(Style::Brands, "intercom", '\u{f7af}', "\u{f7af}");
    /// `fa-brands fa-internet-archive`.
    pub const INTERNET_ARCHIVE: Icon =
        Icon::new(Style::Brands, "internet-archive", '\u{e8b1}', "\u{e8b1}");
    /// `fa-brands fa-internet-explorer`.
    pub const INTERNET_EXPLORER: Icon =
        Icon::new(Style::Brands, "internet-explorer", '\u{f26b}', "\u{f26b}");
    /// `fa-brands fa-invision`.
    pub const INVISION: Icon = Icon::new(Style::Brands, "invision", '\u{f7b0}', "\u{f7b0}");
    /// `fa-brands fa-ioxhost`.
    pub const IOXHOST: Icon = Icon::new(Style::Brands, "ioxhost", '\u{f208}', "\u{f208}");
    /// `fa-brands fa-itch-io`.
    pub const ITCH_IO: Icon = Icon::new(Style::Brands, "itch-io", '\u{f83a}', "\u{f83a}");
    /// `fa-brands fa-itunes`.
    pub const ITUNES: Icon = Icon::new(Style::Brands, "itunes", '\u{f3b4}', "\u{f3b4}");
    /// `fa-brands fa-itunes-note`.
    pub const ITUNES_NOTE: Icon = Icon::new(Style::Brands, "itunes-note", '\u{f3b5}', "\u{f3b5}");
    /// `fa-brands fa-java`.
    pub const JAVA: Icon = Icon::new(Style::Brands, "java", '\u{f4e4}', "\u{f4e4}");
    /// `fa-brands fa-jedi-order`.
    pub const JEDI_ORDER: Icon = Icon::new(Style::Brands, "jedi-order", '\u{f50e}', "\u{f50e}");
    /// `fa-brands fa-jenkins`.
    pub const JENKINS: Icon = Icon::new(Style::Brands, "jenkins", '\u{f3b6}', "\u{f3b6}");
    /// `fa-brands fa-jira`.
    pub const JIRA: Icon = Icon::new(Style::Brands, "jira", '\u{f7b1}', "\u{f7b1}");
    /// `fa-brands fa-joget`.
    pub const JOGET: Icon = Icon::new(Style::Brands, "joget", '\u{f3b7}', "\u{f3b7}");
    /// `fa-brands fa-joomla`.
    pub const JOOMLA: Icon = Icon::new(Style::Brands, "joomla", '\u{f1aa}', "\u{f1aa}");
    /// `fa-brands fa-js`.
    pub const JS: Icon = Icon::new(Style::Brands, "js", '\u{f3b8}', "\u{f3b8}");
    /// `fa-brands fa-js-square`.
    pub const JS_SQUARE: Icon = Icon::new(Style::Brands, "js-square", '\u{f3b9}', "\u{f3b9}");
    /// `fa-brands fa-jsfiddle`.
    pub const JSFIDDLE: Icon = Icon::new(Style::Brands, "jsfiddle", '\u{f1cc}', "\u{f1cc}");
    /// `fa-brands fa-julia`.
    pub const JULIA: Icon = Icon::new(Style::Brands, "julia", '\u{e852}', "\u{e852}");
    /// `fa-brands fa-jxl`.
    pub const JXL: Icon = Icon::new(Style::Brands, "jxl", '\u{e67b}', "\u{e67b}");
    /// `fa-brands fa-kaggle`.
    pub const KAGGLE: Icon = Icon::new(Style::Brands, "kaggle", '\u{f5fa}', "\u{f5fa}");
    /// `fa-brands fa-kakao-talk`.
    pub const KAKAO_TALK: Icon = Icon::new(Style::Brands, "kakao-talk", '\u{e7d7}', "\u{e7d7}");
    /// `fa-brands fa-keybase`.
    pub const KEYBASE: Icon = Icon::new(Style::Brands, "keybase", '\u{f4f5}', "\u{f4f5}");
    /// `fa-brands fa-keycdn`.
    pub const KEYCDN: Icon = Icon::new(Style::Brands, "keycdn", '\u{f3ba}', "\u{f3ba}");
    /// `fa-brands fa-kickstarter`.
    pub const KICKSTARTER: Icon = Icon::new(Style::Brands, "kickstarter", '\u{f3bb}', "\u{f3bb}");
    /// `fa-brands fa-kickstarter-k`.
    pub const KICKSTARTER_K: Icon =
        Icon::new(Style::Brands, "kickstarter-k", '\u{f3bc}', "\u{f3bc}");
    /// `fa-brands fa-ko-fi`.
    pub const KO_FI: Icon = Icon::new(Style::Brands, "ko-fi", '\u{e856}', "\u{e856}");
    /// `fa-brands fa-korvue`.
    pub const KORVUE: Icon = Icon::new(Style::Brands, "korvue", '\u{f42f}', "\u{f42f}");
    /// `fa-brands fa-kubernetes`.
    pub const KUBERNETES: Icon = Icon::new(Style::Brands, "kubernetes", '\u{e857}', "\u{e857}");
    /// `fa-brands fa-laravel`.
    pub const LARAVEL: Icon = Icon::new(Style::Brands, "laravel", '\u{f3bd}', "\u{f3bd}");
    /// `fa-brands fa-lastfm`.
    pub const LASTFM: Icon = Icon::new(Style::Brands, "lastfm", '\u{f202}', "\u{f202}");
    /// `fa-brands fa-lastfm-square`.
    pub const LASTFM_SQUARE: Icon =
        Icon::new(Style::Brands, "lastfm-square", '\u{f203}', "\u{f203}");
    /// `fa-brands fa-leanpub`.
    pub const LEANPUB: Icon = Icon::new(Style::Brands, "leanpub", '\u{f212}', "\u{f212}");
    /// `fa-brands fa-leetcode`.
    pub const LEETCODE: Icon = Icon::new(Style::Brands, "leetcode", '\u{e86a}', "\u{e86a}");
    /// `fa-brands fa-less`.
    pub const LESS: Icon = Icon::new(Style::Brands, "less", '\u{f41d}', "\u{f41d}");
    /// `fa-brands fa-lets-encrypt`.
    pub const LETS_ENCRYPT: Icon = Icon::new(Style::Brands, "lets-encrypt", '\u{e8b2}', "\u{e8b2}");
    /// `fa-brands fa-letterboxd`.
    pub const LETTERBOXD: Icon = Icon::new(Style::Brands, "letterboxd", '\u{e62d}', "\u{e62d}");
    /// `fa-brands fa-line`.
    pub const LINE: Icon = Icon::new(Style::Brands, "line", '\u{f3c0}', "\u{f3c0}");
    /// `fa-brands fa-linkedin`.
    pub const LINKEDIN: Icon = Icon::new(Style::Brands, "linkedin", '\u{f08c}', "\u{f08c}");
    /// `fa-brands fa-linkedin-in`.
    pub const LINKEDIN_IN: Icon = Icon::new(Style::Brands, "linkedin-in", '\u{f0e1}', "\u{f0e1}");
    /// `fa-brands fa-linktree`.
    pub const LINKTREE: Icon = Icon::new(Style::Brands, "linktree", '\u{e7d8}', "\u{e7d8}");
    /// `fa-brands fa-linode`.
    pub const LINODE: Icon = Icon::new(Style::Brands, "linode", '\u{f2b8}', "\u{f2b8}");
    /// `fa-brands fa-linux`.
    pub const LINUX: Icon = Icon::new(Style::Brands, "linux", '\u{f17c}', "\u{f17c}");
    /// `fa-brands fa-lumon`.
    pub const LUMON: Icon = Icon::new(Style::Brands, "lumon", '\u{e7e2}', "\u{e7e2}");
    /// `fa-brands fa-lumon-drop`.
    pub const LUMON_DROP: Icon = Icon::new(Style::Brands, "lumon-drop", '\u{e7e3}', "\u{e7e3}");
    /// `fa-brands fa-lyft`.
    pub const LYFT: Icon = Icon::new(Style::Brands, "lyft", '\u{f3c3}', "\u{f3c3}");
    /// `fa-brands fa-magento`.
    pub const MAGENTO: Icon = Icon::new(Style::Brands, "magento", '\u{f3c4}', "\u{f3c4}");
    /// `fa-brands fa-mailchimp`.
    pub const MAILCHIMP: Icon = Icon::new(Style::Brands, "mailchimp", '\u{f59e}', "\u{f59e}");
    /// `fa-brands fa-mandalorian`.
    pub const MANDALORIAN: Icon = Icon::new(Style::Brands, "mandalorian", '\u{f50f}', "\u{f50f}");
    /// `fa-brands fa-markdown`.
    pub const MARKDOWN: Icon = Icon::new(Style::Brands, "markdown", '\u{f60f}', "\u{f60f}");
    /// `fa-brands fa-mastodon`.
    pub const MASTODON: Icon = Icon::new(Style::Brands, "mastodon", '\u{f4f6}', "\u{f4f6}");
    /// `fa-brands fa-matrix`.
    pub const MATRIX: Icon = Icon::new(Style::Brands, "matrix", '\u{e8b3}', "\u{e8b3}");
    /// `fa-brands fa-mattermost`.
    pub const MATTERMOST: Icon = Icon::new(Style::Brands, "mattermost", '\u{e8b4}', "\u{e8b4}");
    /// `fa-brands fa-maxcdn`.
    pub const MAXCDN: Icon = Icon::new(Style::Brands, "maxcdn", '\u{f136}', "\u{f136}");
    /// `fa-brands fa-mdb`.
    pub const MDB: Icon = Icon::new(Style::Brands, "mdb", '\u{f8ca}', "\u{f8ca}");
    /// `fa-brands fa-medapps`.
    pub const MEDAPPS: Icon = Icon::new(Style::Brands, "medapps", '\u{f3c6}', "\u{f3c6}");
    /// `fa-brands fa-medium`.
    pub const MEDIUM: Icon = Icon::new(Style::Brands, "medium", '\u{f23a}', "\u{f23a}");
    /// `fa-brands fa-medium-m`.
    pub const MEDIUM_M: Icon = Icon::new(Style::Brands, "medium-m", '\u{f23a}', "\u{f23a}");
    /// `fa-brands fa-medrt`.
    pub const MEDRT: Icon = Icon::new(Style::Brands, "medrt", '\u{f3c8}', "\u{f3c8}");
    /// `fa-brands fa-meetup`.
    pub const MEETUP: Icon = Icon::new(Style::Brands, "meetup", '\u{f2e0}', "\u{f2e0}");
    /// `fa-brands fa-megaport`.
    pub const MEGAPORT: Icon = Icon::new(Style::Brands, "megaport", '\u{f5a3}', "\u{f5a3}");
    /// `fa-brands fa-mendeley`.
    pub const MENDELEY: Icon = Icon::new(Style::Brands, "mendeley", '\u{f7b3}', "\u{f7b3}");
    /// `fa-brands fa-meta`.
    pub const META: Icon = Icon::new(Style::Brands, "meta", '\u{e49b}', "\u{e49b}");
    /// `fa-brands fa-microblog`.
    pub const MICROBLOG: Icon = Icon::new(Style::Brands, "microblog", '\u{e01a}', "\u{e01a}");
    /// `fa-brands fa-microsoft`.
    pub const MICROSOFT: Icon = Icon::new(Style::Brands, "microsoft", '\u{f3ca}', "\u{f3ca}");
    /// `fa-brands fa-mintbit`.
    pub const MINTBIT: Icon = Icon::new(Style::Brands, "mintbit", '\u{e62f}', "\u{e62f}");
    /// `fa-brands fa-mix`.
    pub const MIX: Icon = Icon::new(Style::Brands, "mix", '\u{f3cb}', "\u{f3cb}");
    /// `fa-brands fa-mixcloud`.
    pub const MIXCLOUD: Icon = Icon::new(Style::Brands, "mixcloud", '\u{f289}', "\u{f289}");
    /// `fa-brands fa-mixer`.
    pub const MIXER: Icon = Icon::new(Style::Brands, "mixer", '\u{e056}', "\u{e056}");
    /// `fa-brands fa-mizuni`.
    pub const MIZUNI: Icon = Icon::new(Style::Brands, "mizuni", '\u{f3cc}', "\u{f3cc}");
    /// `fa-brands fa-modx`.
    pub const MODX: Icon = Icon::new(Style::Brands, "modx", '\u{f285}', "\u{f285}");
    /// `fa-brands fa-monero`.
    pub const MONERO: Icon = Icon::new(Style::Brands, "monero", '\u{f3d0}', "\u{f3d0}");
    /// `fa-brands fa-napster`.
    pub const NAPSTER: Icon = Icon::new(Style::Brands, "napster", '\u{f3d2}', "\u{f3d2}");
    /// `fa-brands fa-neos`.
    pub const NEOS: Icon = Icon::new(Style::Brands, "neos", '\u{f612}', "\u{f612}");
    /// `fa-brands fa-nextcloud`.
    pub const NEXTCLOUD: Icon = Icon::new(Style::Brands, "nextcloud", '\u{e8b5}', "\u{e8b5}");
    /// `fa-brands fa-nfc-directional`.
    pub const NFC_DIRECTIONAL: Icon =
        Icon::new(Style::Brands, "nfc-directional", '\u{e530}', "\u{e530}");
    /// `fa-brands fa-nfc-symbol`.
    pub const NFC_SYMBOL: Icon = Icon::new(Style::Brands, "nfc-symbol", '\u{e531}', "\u{e531}");
    /// `fa-brands fa-nimblr`.
    pub const NIMBLR: Icon = Icon::new(Style::Brands, "nimblr", '\u{f5a8}', "\u{f5a8}");
    /// `fa-brands fa-node`.
    pub const NODE: Icon = Icon::new(Style::Brands, "node", '\u{f419}', "\u{f419}");
    /// `fa-brands fa-node-js`.
    pub const NODE_JS: Icon = Icon::new(Style::Brands, "node-js", '\u{f3d3}', "\u{f3d3}");
    /// `fa-brands fa-notion`.
    pub const NOTION: Icon = Icon::new(Style::Brands, "notion", '\u{e7d9}', "\u{e7d9}");
    /// `fa-brands fa-npm`.
    pub const NPM: Icon = Icon::new(Style::Brands, "npm", '\u{f3d4}', "\u{f3d4}");
    /// `fa-brands fa-ns8`.
    pub const NS8: Icon = Icon::new(Style::Brands, "ns8", '\u{f3d5}', "\u{f3d5}");
    /// `fa-brands fa-nutritionix`.
    pub const NUTRITIONIX: Icon = Icon::new(Style::Brands, "nutritionix", '\u{f3d6}', "\u{f3d6}");
    /// `fa-brands fa-obs-studio`.
    pub const OBS_STUDIO: Icon = Icon::new(Style::Brands, "obs-studio", '\u{e8c0}', "\u{e8c0}");
    /// `fa-brands fa-obsidian`.
    pub const OBSIDIAN: Icon = Icon::new(Style::Brands, "obsidian", '\u{e879}', "\u{e879}");
    /// `fa-brands fa-octopus-deploy`.
    pub const OCTOPUS_DEPLOY: Icon =
        Icon::new(Style::Brands, "octopus-deploy", '\u{e082}', "\u{e082}");
    /// `fa-brands fa-odnoklassniki`.
    pub const ODNOKLASSNIKI: Icon =
        Icon::new(Style::Brands, "odnoklassniki", '\u{f263}', "\u{f263}");
    /// `fa-brands fa-odnoklassniki-square`.
    pub const ODNOKLASSNIKI_SQUARE: Icon = Icon::new(
        Style::Brands,
        "odnoklassniki-square",
        '\u{f264}',
        "\u{f264}",
    );
    /// `fa-brands fa-odysee`.
    pub const ODYSEE: Icon = Icon::new(Style::Brands, "odysee", '\u{e5c6}', "\u{e5c6}");
    /// `fa-brands fa-old-republic`.
    pub const OLD_REPUBLIC: Icon = Icon::new(Style::Brands, "old-republic", '\u{f510}', "\u{f510}");
    /// `fa-brands fa-openai`.
    pub const OPENAI: Icon = Icon::new(Style::Brands, "openai", '\u{e7cf}', "\u{e7cf}");
    /// `fa-brands fa-opencart`.
    pub const OPENCART: Icon = Icon::new(Style::Brands, "opencart", '\u{f23d}', "\u{f23d}");
    /// `fa-brands fa-openid`.
    pub const OPENID: Icon = Icon::new(Style::Brands, "openid", '\u{f19b}', "\u{f19b}");
    /// `fa-brands fa-openstreetmap`.
    pub const OPENSTREETMAP: Icon =
        Icon::new(Style::Brands, "openstreetmap", '\u{e86b}', "\u{e86b}");
    /// `fa-brands fa-opensuse`.
    pub const OPENSUSE: Icon = Icon::new(Style::Brands, "opensuse", '\u{e62b}', "\u{e62b}");
    /// `fa-brands fa-opera`.
    pub const OPERA: Icon = Icon::new(Style::Brands, "opera", '\u{f26a}', "\u{f26a}");
    /// `fa-brands fa-optin-monster`.
    pub const OPTIN_MONSTER: Icon =
        Icon::new(Style::Brands, "optin-monster", '\u{f23c}', "\u{f23c}");
    /// `fa-brands fa-orcid`.
    pub const ORCID: Icon = Icon::new(Style::Brands, "orcid", '\u{f8d2}', "\u{f8d2}");
    /// `fa-brands fa-osi`.
    pub const OSI: Icon = Icon::new(Style::Brands, "osi", '\u{f41a}', "\u{f41a}");
    /// `fa-brands fa-padlet`.
    pub const PADLET: Icon = Icon::new(Style::Brands, "padlet", '\u{e4a0}', "\u{e4a0}");
    /// `fa-brands fa-page4`.
    pub const PAGE4: Icon = Icon::new(Style::Brands, "page4", '\u{f3d7}', "\u{f3d7}");
    /// `fa-brands fa-pagelines`.
    pub const PAGELINES: Icon = Icon::new(Style::Brands, "pagelines", '\u{f18c}', "\u{f18c}");
    /// `fa-brands fa-palfed`.
    pub const PALFED: Icon = Icon::new(Style::Brands, "palfed", '\u{f3d8}', "\u{f3d8}");
    /// `fa-brands fa-pandora`.
    pub const PANDORA: Icon = Icon::new(Style::Brands, "pandora", '\u{e7da}', "\u{e7da}");
    /// `fa-brands fa-patreon`.
    pub const PATREON: Icon = Icon::new(Style::Brands, "patreon", '\u{f3d9}', "\u{f3d9}");
    /// `fa-brands fa-paypal`.
    pub const PAYPAL: Icon = Icon::new(Style::Brands, "paypal", '\u{f1ed}', "\u{f1ed}");
    /// `fa-brands fa-perbyte`.
    pub const PERBYTE: Icon = Icon::new(Style::Brands, "perbyte", '\u{e083}', "\u{e083}");
    /// `fa-brands fa-periscope`.
    pub const PERISCOPE: Icon = Icon::new(Style::Brands, "periscope", '\u{f3da}', "\u{f3da}");
    /// `fa-brands fa-phabricator`.
    pub const PHABRICATOR: Icon = Icon::new(Style::Brands, "phabricator", '\u{f3db}', "\u{f3db}");
    /// `fa-brands fa-phoenix-framework`.
    pub const PHOENIX_FRAMEWORK: Icon =
        Icon::new(Style::Brands, "phoenix-framework", '\u{f3dc}', "\u{f3dc}");
    /// `fa-brands fa-phoenix-squadron`.
    pub const PHOENIX_SQUADRON: Icon =
        Icon::new(Style::Brands, "phoenix-squadron", '\u{f511}', "\u{f511}");
    /// `fa-brands fa-php`.
    pub const PHP: Icon = Icon::new(Style::Brands, "php", '\u{f457}', "\u{f457}");
    /// `fa-brands fa-pied-piper`.
    pub const PIED_PIPER: Icon = Icon::new(Style::Brands, "pied-piper", '\u{f2ae}', "\u{f2ae}");
    /// `fa-brands fa-pied-piper-alt`.
    pub const PIED_PIPER_ALT: Icon =
        Icon::new(Style::Brands, "pied-piper-alt", '\u{f1a8}', "\u{f1a8}");
    /// `fa-brands fa-pied-piper-hat`.
    pub const PIED_PIPER_HAT: Icon =
        Icon::new(Style::Brands, "pied-piper-hat", '\u{f4e5}', "\u{f4e5}");
    /// `fa-brands fa-pied-piper-pp`.
    pub const PIED_PIPER_PP: Icon =
        Icon::new(Style::Brands, "pied-piper-pp", '\u{f1a7}', "\u{f1a7}");
    /// `fa-brands fa-pied-piper-square`.
    pub const PIED_PIPER_SQUARE: Icon =
        Icon::new(Style::Brands, "pied-piper-square", '\u{e01e}', "\u{e01e}");
    /// `fa-brands fa-pinterest`.
    pub const PINTEREST: Icon = Icon::new(Style::Brands, "pinterest", '\u{f0d2}', "\u{f0d2}");
    /// `fa-brands fa-pinterest-p`.
    pub const PINTEREST_P: Icon = Icon::new(Style::Brands, "pinterest-p", '\u{f231}', "\u{f231}");
    /// `fa-brands fa-pinterest-square`.
    pub const PINTEREST_SQUARE: Icon =
        Icon::new(Style::Brands, "pinterest-square", '\u{f0d3}', "\u{f0d3}");
    /// `fa-brands fa-pix`.
    pub const PIX: Icon = Icon::new(Style::Brands, "pix", '\u{e43a}', "\u{e43a}");
    /// `fa-brands fa-pixelfed`.
    pub const PIXELFED: Icon = Icon::new(Style::Brands, "pixelfed", '\u{e7db}', "\u{e7db}");
    /// `fa-brands fa-pixiv`.
    pub const PIXIV: Icon = Icon::new(Style::Brands, "pixiv", '\u{e640}', "\u{e640}");
    /// `fa-brands fa-playstation`.
    pub const PLAYSTATION: Icon = Icon::new(Style::Brands, "playstation", '\u{f3df}', "\u{f3df}");
    /// `fa-brands fa-postgresql`.
    pub const POSTGRESQL: Icon = Icon::new(Style::Brands, "postgresql", '\u{e858}', "\u{e858}");
    /// `fa-brands fa-product-hunt`.
    pub const PRODUCT_HUNT: Icon = Icon::new(Style::Brands, "product-hunt", '\u{f288}', "\u{f288}");
    /// `fa-brands fa-pushed`.
    pub const PUSHED: Icon = Icon::new(Style::Brands, "pushed", '\u{f3e1}', "\u{f3e1}");
    /// `fa-brands fa-python`.
    pub const PYTHON: Icon = Icon::new(Style::Brands, "python", '\u{f3e2}', "\u{f3e2}");
    /// `fa-brands fa-qq`.
    pub const QQ: Icon = Icon::new(Style::Brands, "qq", '\u{f1d6}', "\u{f1d6}");
    /// `fa-brands fa-quinscape`.
    pub const QUINSCAPE: Icon = Icon::new(Style::Brands, "quinscape", '\u{f459}', "\u{f459}");
    /// `fa-brands fa-quora`.
    pub const QUORA: Icon = Icon::new(Style::Brands, "quora", '\u{f2c4}', "\u{f2c4}");
    /// `fa-brands fa-r-project`.
    pub const R_PROJECT: Icon = Icon::new(Style::Brands, "r-project", '\u{f4f7}', "\u{f4f7}");
    /// `fa-brands fa-raspberry-pi`.
    pub const RASPBERRY_PI: Icon = Icon::new(Style::Brands, "raspberry-pi", '\u{f7bb}', "\u{f7bb}");
    /// `fa-brands fa-ravelry`.
    pub const RAVELRY: Icon = Icon::new(Style::Brands, "ravelry", '\u{f2d9}', "\u{f2d9}");
    /// `fa-brands fa-react`.
    pub const REACT: Icon = Icon::new(Style::Brands, "react", '\u{f41b}', "\u{f41b}");
    /// `fa-brands fa-reacteurope`.
    pub const REACTEUROPE: Icon = Icon::new(Style::Brands, "reacteurope", '\u{f75d}', "\u{f75d}");
    /// `fa-brands fa-readme`.
    pub const README: Icon = Icon::new(Style::Brands, "readme", '\u{f4d5}', "\u{f4d5}");
    /// `fa-brands fa-rebel`.
    pub const REBEL: Icon = Icon::new(Style::Brands, "rebel", '\u{f1d0}', "\u{f1d0}");
    /// `fa-brands fa-red-river`.
    pub const RED_RIVER: Icon = Icon::new(Style::Brands, "red-river", '\u{f3e3}', "\u{f3e3}");
    /// `fa-brands fa-reddit`.
    pub const REDDIT: Icon = Icon::new(Style::Brands, "reddit", '\u{f1a1}', "\u{f1a1}");
    /// `fa-brands fa-reddit-alien`.
    pub const REDDIT_ALIEN: Icon = Icon::new(Style::Brands, "reddit-alien", '\u{f281}', "\u{f281}");
    /// `fa-brands fa-reddit-square`.
    pub const REDDIT_SQUARE: Icon =
        Icon::new(Style::Brands, "reddit-square", '\u{f1a2}', "\u{f1a2}");
    /// `fa-brands fa-redhat`.
    pub const REDHAT: Icon = Icon::new(Style::Brands, "redhat", '\u{f7bc}', "\u{f7bc}");
    /// `fa-brands fa-rendact`.
    pub const RENDACT: Icon = Icon::new(Style::Brands, "rendact", '\u{f3e4}', "\u{f3e4}");
    /// `fa-brands fa-renren`.
    pub const RENREN: Icon = Icon::new(Style::Brands, "renren", '\u{f18b}', "\u{f18b}");
    /// `fa-brands fa-replyd`.
    pub const REPLYD: Icon = Icon::new(Style::Brands, "replyd", '\u{f3e6}', "\u{f3e6}");
    /// `fa-brands fa-researchgate`.
    pub const RESEARCHGATE: Icon = Icon::new(Style::Brands, "researchgate", '\u{f4f8}', "\u{f4f8}");
    /// `fa-brands fa-resolving`.
    pub const RESOLVING: Icon = Icon::new(Style::Brands, "resolving", '\u{f3e7}', "\u{f3e7}");
    /// `fa-brands fa-rev`.
    pub const REV: Icon = Icon::new(Style::Brands, "rev", '\u{f5b2}', "\u{f5b2}");
    /// `fa-brands fa-roblox-creator-studio`.
    pub const ROBLOX_CREATOR_STUDIO: Icon = Icon::new(
        Style::Brands,
        "roblox-creator-studio",
        '\u{e8b6}',
        "\u{e8b6}",
    );
    /// `fa-brands fa-rocketchat`.
    pub const ROCKETCHAT: Icon = Icon::new(Style::Brands, "rocketchat", '\u{f3e8}', "\u{f3e8}");
    /// `fa-brands fa-rockrms`.
    pub const ROCKRMS: Icon = Icon::new(Style::Brands, "rockrms", '\u{f3e9}', "\u{f3e9}");
    /// `fa-brands fa-ror`.
    pub const ROR: Icon = Icon::new(Style::Brands, "ror", '\u{e8bd}', "\u{e8bd}");
    /// `fa-brands fa-rust`.
    pub const RUST: Icon = Icon::new(Style::Brands, "rust", '\u{e07a}', "\u{e07a}");
    /// `fa-brands fa-safari`.
    pub const SAFARI: Icon = Icon::new(Style::Brands, "safari", '\u{f267}', "\u{f267}");
    /// `fa-brands fa-salesforce`.
    pub const SALESFORCE: Icon = Icon::new(Style::Brands, "salesforce", '\u{f83b}', "\u{f83b}");
    /// `fa-brands fa-sass`.
    pub const SASS: Icon = Icon::new(Style::Brands, "sass", '\u{f41e}', "\u{f41e}");
    /// `fa-brands fa-scaleway`.
    pub const SCALEWAY: Icon = Icon::new(Style::Brands, "scaleway", '\u{e859}', "\u{e859}");
    /// `fa-brands fa-schlix`.
    pub const SCHLIX: Icon = Icon::new(Style::Brands, "schlix", '\u{f3ea}', "\u{f3ea}");
    /// `fa-brands fa-screenpal`.
    pub const SCREENPAL: Icon = Icon::new(Style::Brands, "screenpal", '\u{e570}', "\u{e570}");
    /// `fa-brands fa-scribd`.
    pub const SCRIBD: Icon = Icon::new(Style::Brands, "scribd", '\u{f28a}', "\u{f28a}");
    /// `fa-brands fa-searchengin`.
    pub const SEARCHENGIN: Icon = Icon::new(Style::Brands, "searchengin", '\u{f3eb}', "\u{f3eb}");
    /// `fa-brands fa-sellcast`.
    pub const SELLCAST: Icon = Icon::new(Style::Brands, "sellcast", '\u{f2da}', "\u{f2da}");
    /// `fa-brands fa-sellsy`.
    pub const SELLSY: Icon = Icon::new(Style::Brands, "sellsy", '\u{f213}', "\u{f213}");
    /// `fa-brands fa-servicestack`.
    pub const SERVICESTACK: Icon = Icon::new(Style::Brands, "servicestack", '\u{f3ec}', "\u{f3ec}");
    /// `fa-brands fa-shirtsinbulk`.
    pub const SHIRTSINBULK: Icon = Icon::new(Style::Brands, "shirtsinbulk", '\u{f214}', "\u{f214}");
    /// `fa-brands fa-shoelace`.
    pub const SHOELACE: Icon = Icon::new(Style::Brands, "shoelace", '\u{e60c}', "\u{e60c}");
    /// `fa-brands fa-shopify`.
    pub const SHOPIFY: Icon = Icon::new(Style::Brands, "shopify", '\u{e057}', "\u{e057}");
    /// `fa-brands fa-shopware`.
    pub const SHOPWARE: Icon = Icon::new(Style::Brands, "shopware", '\u{f5b5}', "\u{f5b5}");
    /// `fa-brands fa-signal-messenger`.
    pub const SIGNAL_MESSENGER: Icon =
        Icon::new(Style::Brands, "signal-messenger", '\u{e663}', "\u{e663}");
    /// `fa-brands fa-simplybuilt`.
    pub const SIMPLYBUILT: Icon = Icon::new(Style::Brands, "simplybuilt", '\u{f215}', "\u{f215}");
    /// `fa-brands fa-sistrix`.
    pub const SISTRIX: Icon = Icon::new(Style::Brands, "sistrix", '\u{f3ee}', "\u{f3ee}");
    /// `fa-brands fa-sith`.
    pub const SITH: Icon = Icon::new(Style::Brands, "sith", '\u{f512}', "\u{f512}");
    /// `fa-brands fa-sitrox`.
    pub const SITROX: Icon = Icon::new(Style::Brands, "sitrox", '\u{e44a}', "\u{e44a}");
    /// `fa-brands fa-sketch`.
    pub const SKETCH: Icon = Icon::new(Style::Brands, "sketch", '\u{f7c6}', "\u{f7c6}");
    /// `fa-brands fa-skyatlas`.
    pub const SKYATLAS: Icon = Icon::new(Style::Brands, "skyatlas", '\u{f216}', "\u{f216}");
    /// `fa-brands fa-skype`.
    pub const SKYPE: Icon = Icon::new(Style::Brands, "skype", '\u{f17e}', "\u{f17e}");
    /// `fa-brands fa-slack`.
    pub const SLACK: Icon = Icon::new(Style::Brands, "slack", '\u{f198}', "\u{f198}");
    /// `fa-brands fa-slack-hash`.
    pub const SLACK_HASH: Icon = Icon::new(Style::Brands, "slack-hash", '\u{f198}', "\u{f198}");
    /// `fa-brands fa-slideshare`.
    pub const SLIDESHARE: Icon = Icon::new(Style::Brands, "slideshare", '\u{f1e7}', "\u{f1e7}");
    /// `fa-brands fa-snapchat`.
    pub const SNAPCHAT: Icon = Icon::new(Style::Brands, "snapchat", '\u{f2ab}', "\u{f2ab}");
    /// `fa-brands fa-snapchat-ghost`.
    pub const SNAPCHAT_GHOST: Icon =
        Icon::new(Style::Brands, "snapchat-ghost", '\u{f2ab}', "\u{f2ab}");
    /// `fa-brands fa-snapchat-square`.
    pub const SNAPCHAT_SQUARE: Icon =
        Icon::new(Style::Brands, "snapchat-square", '\u{f2ad}', "\u{f2ad}");
    /// `fa-brands fa-solana`.
    pub const SOLANA: Icon = Icon::new(Style::Brands, "solana", '\u{e85e}', "\u{e85e}");
    /// `fa-brands fa-soundcloud`.
    pub const SOUNDCLOUD: Icon = Icon::new(Style::Brands, "soundcloud", '\u{f1be}', "\u{f1be}");
    /// `fa-brands fa-sourcetree`.
    pub const SOURCETREE: Icon = Icon::new(Style::Brands, "sourcetree", '\u{f7d3}', "\u{f7d3}");
    /// `fa-brands fa-space-awesome`.
    pub const SPACE_AWESOME: Icon =
        Icon::new(Style::Brands, "space-awesome", '\u{e5ac}', "\u{e5ac}");
    /// `fa-brands fa-speakap`.
    pub const SPEAKAP: Icon = Icon::new(Style::Brands, "speakap", '\u{f3f3}', "\u{f3f3}");
    /// `fa-brands fa-speaker-deck`.
    pub const SPEAKER_DECK: Icon = Icon::new(Style::Brands, "speaker-deck", '\u{f83c}', "\u{f83c}");
    /// `fa-brands fa-spotify`.
    pub const SPOTIFY: Icon = Icon::new(Style::Brands, "spotify", '\u{f1bc}', "\u{f1bc}");
    /// `fa-brands fa-square-behance`.
    pub const SQUARE_BEHANCE: Icon =
        Icon::new(Style::Brands, "square-behance", '\u{f1b5}', "\u{f1b5}");
    /// `fa-brands fa-square-bluesky`.
    pub const SQUARE_BLUESKY: Icon =
        Icon::new(Style::Brands, "square-bluesky", '\u{e6a3}', "\u{e6a3}");
    /// `fa-brands fa-square-build-awesome-stroke`.
    pub const SQUARE_BUILD_AWESOME_STROKE: Icon = Icon::new(
        Style::Brands,
        "square-build-awesome-stroke",
        '\u{e8b7}',
        "\u{e8b7}",
    );
    /// `fa-brands fa-square-deskpro`.
    pub const SQUARE_DESKPRO: Icon =
        Icon::new(Style::Brands, "square-deskpro", '\u{e844}', "\u{e844}");
    /// `fa-brands fa-square-dribbble`.
    pub const SQUARE_DRIBBBLE: Icon =
        Icon::new(Style::Brands, "square-dribbble", '\u{f397}', "\u{f397}");
    /// `fa-brands fa-square-facebook`.
    pub const SQUARE_FACEBOOK: Icon =
        Icon::new(Style::Brands, "square-facebook", '\u{f082}', "\u{f082}");
    /// `fa-brands fa-square-figma`.
    pub const SQUARE_FIGMA: Icon = Icon::new(Style::Brands, "square-figma", '\u{e7e4}', "\u{e7e4}");
    /// `fa-brands fa-square-font-awesome`.
    pub const SQUARE_FONT_AWESOME: Icon =
        Icon::new(Style::Brands, "square-font-awesome", '\u{e5ad}', "\u{e5ad}");
    /// `fa-brands fa-square-font-awesome-stroke`.
    pub const SQUARE_FONT_AWESOME_STROKE: Icon = Icon::new(
        Style::Brands,
        "square-font-awesome-stroke",
        '\u{f35c}',
        "\u{f35c}",
    );
    /// `fa-brands fa-square-git`.
    pub const SQUARE_GIT: Icon = Icon::new(Style::Brands, "square-git", '\u{f1d2}', "\u{f1d2}");
    /// `fa-brands fa-square-github`.
    pub const SQUARE_GITHUB: Icon =
        Icon::new(Style::Brands, "square-github", '\u{f092}', "\u{f092}");
    /// `fa-brands fa-square-gitlab`.
    pub const SQUARE_GITLAB: Icon =
        Icon::new(Style::Brands, "square-gitlab", '\u{e5ae}', "\u{e5ae}");
    /// `fa-brands fa-square-google-plus`.
    pub const SQUARE_GOOGLE_PLUS: Icon =
        Icon::new(Style::Brands, "square-google-plus", '\u{f0d4}', "\u{f0d4}");
    /// `fa-brands fa-square-hacker-news`.
    pub const SQUARE_HACKER_NEWS: Icon =
        Icon::new(Style::Brands, "square-hacker-news", '\u{f3af}', "\u{f3af}");
    /// `fa-brands fa-square-instagram`.
    pub const SQUARE_INSTAGRAM: Icon =
        Icon::new(Style::Brands, "square-instagram", '\u{e055}', "\u{e055}");
    /// `fa-brands fa-square-js`.
    pub const SQUARE_JS: Icon = Icon::new(Style::Brands, "square-js", '\u{f3b9}', "\u{f3b9}");
    /// `fa-brands fa-square-kickstarter`.
    pub const SQUARE_KICKSTARTER: Icon =
        Icon::new(Style::Brands, "square-kickstarter", '\u{f3bb}', "\u{f3bb}");
    /// `fa-brands fa-square-lastfm`.
    pub const SQUARE_LASTFM: Icon =
        Icon::new(Style::Brands, "square-lastfm", '\u{f203}', "\u{f203}");
    /// `fa-brands fa-square-letterboxd`.
    pub const SQUARE_LETTERBOXD: Icon =
        Icon::new(Style::Brands, "square-letterboxd", '\u{e62e}', "\u{e62e}");
    /// `fa-brands fa-square-linkedin`.
    pub const SQUARE_LINKEDIN: Icon =
        Icon::new(Style::Brands, "square-linkedin", '\u{e7d0}', "\u{e7d0}");
    /// `fa-brands fa-square-odnoklassniki`.
    pub const SQUARE_ODNOKLASSNIKI: Icon = Icon::new(
        Style::Brands,
        "square-odnoklassniki",
        '\u{f264}',
        "\u{f264}",
    );
    /// `fa-brands fa-square-pied-piper`.
    pub const SQUARE_PIED_PIPER: Icon =
        Icon::new(Style::Brands, "square-pied-piper", '\u{e01e}', "\u{e01e}");
    /// `fa-brands fa-square-pinterest`.
    pub const SQUARE_PINTEREST: Icon =
        Icon::new(Style::Brands, "square-pinterest", '\u{f0d3}', "\u{f0d3}");
    /// `fa-brands fa-square-reddit`.
    pub const SQUARE_REDDIT: Icon =
        Icon::new(Style::Brands, "square-reddit", '\u{f1a2}', "\u{f1a2}");
    /// `fa-brands fa-square-snapchat`.
    pub const SQUARE_SNAPCHAT: Icon =
        Icon::new(Style::Brands, "square-snapchat", '\u{f2ad}', "\u{f2ad}");
    /// `fa-brands fa-square-steam`.
    pub const SQUARE_STEAM: Icon = Icon::new(Style::Brands, "square-steam", '\u{f1b7}', "\u{f1b7}");
    /// `fa-brands fa-square-threads`.
    pub const SQUARE_THREADS: Icon =
        Icon::new(Style::Brands, "square-threads", '\u{e619}', "\u{e619}");
    /// `fa-brands fa-square-tumblr`.
    pub const SQUARE_TUMBLR: Icon =
        Icon::new(Style::Brands, "square-tumblr", '\u{f174}', "\u{f174}");
    /// `fa-brands fa-square-twitter`.
    pub const SQUARE_TWITTER: Icon =
        Icon::new(Style::Brands, "square-twitter", '\u{f081}', "\u{f081}");
    /// `fa-brands fa-square-upwork`.
    pub const SQUARE_UPWORK: Icon =
        Icon::new(Style::Brands, "square-upwork", '\u{e67c}', "\u{e67c}");
    /// `fa-brands fa-square-viadeo`.
    pub const SQUARE_VIADEO: Icon =
        Icon::new(Style::Brands, "square-viadeo", '\u{f2aa}', "\u{f2aa}");
    /// `fa-brands fa-square-vimeo`.
    pub const SQUARE_VIMEO: Icon = Icon::new(Style::Brands, "square-vimeo", '\u{f194}', "\u{f194}");
    /// `fa-brands fa-square-web-awesome`.
    pub const SQUARE_WEB_AWESOME: Icon =
        Icon::new(Style::Brands, "square-web-awesome", '\u{e683}', "\u{e683}");
    /// `fa-brands fa-square-web-awesome-stroke`.
    pub const SQUARE_WEB_AWESOME_STROKE: Icon = Icon::new(
        Style::Brands,
        "square-web-awesome-stroke",
        '\u{e684}',
        "\u{e684}",
    );
    /// `fa-brands fa-square-whatsapp`.
    pub const SQUARE_WHATSAPP: Icon =
        Icon::new(Style::Brands, "square-whatsapp", '\u{f40c}', "\u{f40c}");
    /// `fa-brands fa-square-x-twitter`.
    pub const SQUARE_X_TWITTER: Icon =
        Icon::new(Style::Brands, "square-x-twitter", '\u{e61a}', "\u{e61a}");
    /// `fa-brands fa-square-xing`.
    pub const SQUARE_XING: Icon = Icon::new(Style::Brands, "square-xing", '\u{f169}', "\u{f169}");
    /// `fa-brands fa-square-youtube`.
    pub const SQUARE_YOUTUBE: Icon =
        Icon::new(Style::Brands, "square-youtube", '\u{f431}', "\u{f431}");
    /// `fa-brands fa-squarespace`.
    pub const SQUARESPACE: Icon = Icon::new(Style::Brands, "squarespace", '\u{f5be}', "\u{f5be}");
    /// `fa-brands fa-stack-exchange`.
    pub const STACK_EXCHANGE: Icon =
        Icon::new(Style::Brands, "stack-exchange", '\u{f18d}', "\u{f18d}");
    /// `fa-brands fa-stack-overflow`.
    pub const STACK_OVERFLOW: Icon =
        Icon::new(Style::Brands, "stack-overflow", '\u{f16c}', "\u{f16c}");
    /// `fa-brands fa-stackpath`.
    pub const STACKPATH: Icon = Icon::new(Style::Brands, "stackpath", '\u{f842}', "\u{f842}");
    /// `fa-brands fa-staylinked`.
    pub const STAYLINKED: Icon = Icon::new(Style::Brands, "staylinked", '\u{f3f5}', "\u{f3f5}");
    /// `fa-brands fa-steam`.
    pub const STEAM: Icon = Icon::new(Style::Brands, "steam", '\u{f1b6}', "\u{f1b6}");
    /// `fa-brands fa-steam-square`.
    pub const STEAM_SQUARE: Icon = Icon::new(Style::Brands, "steam-square", '\u{f1b7}', "\u{f1b7}");
    /// `fa-brands fa-steam-symbol`.
    pub const STEAM_SYMBOL: Icon = Icon::new(Style::Brands, "steam-symbol", '\u{f3f6}', "\u{f3f6}");
    /// `fa-brands fa-sticker-mule`.
    pub const STICKER_MULE: Icon = Icon::new(Style::Brands, "sticker-mule", '\u{f3f7}', "\u{f3f7}");
    /// `fa-brands fa-storybook`.
    pub const STORYBOOK: Icon = Icon::new(Style::Brands, "storybook", '\u{e8c1}', "\u{e8c1}");
    /// `fa-brands fa-strava`.
    pub const STRAVA: Icon = Icon::new(Style::Brands, "strava", '\u{f428}', "\u{f428}");
    /// `fa-brands fa-stripe`.
    pub const STRIPE: Icon = Icon::new(Style::Brands, "stripe", '\u{f429}', "\u{f429}");
    /// `fa-brands fa-stripe-s`.
    pub const STRIPE_S: Icon = Icon::new(Style::Brands, "stripe-s", '\u{f42a}', "\u{f42a}");
    /// `fa-brands fa-stubber`.
    pub const STUBBER: Icon = Icon::new(Style::Brands, "stubber", '\u{e5c7}', "\u{e5c7}");
    /// `fa-brands fa-studiovinari`.
    pub const STUDIOVINARI: Icon = Icon::new(Style::Brands, "studiovinari", '\u{f3f8}', "\u{f3f8}");
    /// `fa-brands fa-stumbleupon`.
    pub const STUMBLEUPON: Icon = Icon::new(Style::Brands, "stumbleupon", '\u{f1a4}', "\u{f1a4}");
    /// `fa-brands fa-stumbleupon-circle`.
    pub const STUMBLEUPON_CIRCLE: Icon =
        Icon::new(Style::Brands, "stumbleupon-circle", '\u{f1a3}', "\u{f1a3}");
    /// `fa-brands fa-substack`.
    pub const SUBSTACK: Icon = Icon::new(Style::Brands, "substack", '\u{e8b8}', "\u{e8b8}");
    /// `fa-brands fa-superpowers`.
    pub const SUPERPOWERS: Icon = Icon::new(Style::Brands, "superpowers", '\u{f2dd}', "\u{f2dd}");
    /// `fa-brands fa-supple`.
    pub const SUPPLE: Icon = Icon::new(Style::Brands, "supple", '\u{f3f9}', "\u{f3f9}");
    /// `fa-brands fa-supportnow`.
    pub const SUPPORTNOW: Icon = Icon::new(Style::Brands, "supportnow", '\u{e833}', "\u{e833}");
    /// `fa-brands fa-suse`.
    pub const SUSE: Icon = Icon::new(Style::Brands, "suse", '\u{f7d6}', "\u{f7d6}");
    /// `fa-brands fa-svelte`.
    pub const SVELTE: Icon = Icon::new(Style::Brands, "svelte", '\u{e868}', "\u{e868}");
    /// `fa-brands fa-swift`.
    pub const SWIFT: Icon = Icon::new(Style::Brands, "swift", '\u{f8e1}', "\u{f8e1}");
    /// `fa-brands fa-symfony`.
    pub const SYMFONY: Icon = Icon::new(Style::Brands, "symfony", '\u{f83d}', "\u{f83d}");
    /// `fa-brands fa-symfonycasts`.
    pub const SYMFONYCASTS: Icon = Icon::new(Style::Brands, "symfonycasts", '\u{e8ab}', "\u{e8ab}");
    /// `fa-brands fa-tailwind-css`.
    pub const TAILWIND_CSS: Icon = Icon::new(Style::Brands, "tailwind-css", '\u{e866}', "\u{e866}");
    /// `fa-brands fa-teamspeak`.
    pub const TEAMSPEAK: Icon = Icon::new(Style::Brands, "teamspeak", '\u{f4f9}', "\u{f4f9}");
    /// `fa-brands fa-telegram`.
    pub const TELEGRAM: Icon = Icon::new(Style::Brands, "telegram", '\u{f2c6}', "\u{f2c6}");
    /// `fa-brands fa-telegram-plane`.
    pub const TELEGRAM_PLANE: Icon =
        Icon::new(Style::Brands, "telegram-plane", '\u{f2c6}', "\u{f2c6}");
    /// `fa-brands fa-tencent-weibo`.
    pub const TENCENT_WEIBO: Icon =
        Icon::new(Style::Brands, "tencent-weibo", '\u{f1d5}', "\u{f1d5}");
    /// `fa-brands fa-tesla`.
    pub const TESLA: Icon = Icon::new(Style::Brands, "tesla", '\u{e8b9}', "\u{e8b9}");
    /// `fa-brands fa-tex`.
    pub const TEX: Icon = Icon::new(Style::Brands, "tex", '\u{e7ff}', "\u{e7ff}");
    /// `fa-brands fa-the-red-yeti`.
    pub const THE_RED_YETI: Icon = Icon::new(Style::Brands, "the-red-yeti", '\u{f69d}', "\u{f69d}");
    /// `fa-brands fa-themeco`.
    pub const THEMECO: Icon = Icon::new(Style::Brands, "themeco", '\u{f5c6}', "\u{f5c6}");
    /// `fa-brands fa-themeisle`.
    pub const THEMEISLE: Icon = Icon::new(Style::Brands, "themeisle", '\u{f2b2}', "\u{f2b2}");
    /// `fa-brands fa-think-peaks`.
    pub const THINK_PEAKS: Icon = Icon::new(Style::Brands, "think-peaks", '\u{f731}', "\u{f731}");
    /// `fa-brands fa-threads`.
    pub const THREADS: Icon = Icon::new(Style::Brands, "threads", '\u{e618}', "\u{e618}");
    /// `fa-brands fa-threema`.
    pub const THREEMA: Icon = Icon::new(Style::Brands, "threema", '\u{e85f}', "\u{e85f}");
    /// `fa-brands fa-tidal`.
    pub const TIDAL: Icon = Icon::new(Style::Brands, "tidal", '\u{e7dc}', "\u{e7dc}");
    /// `fa-brands fa-tiktok`.
    pub const TIKTOK: Icon = Icon::new(Style::Brands, "tiktok", '\u{e07b}', "\u{e07b}");
    /// `fa-brands fa-tor-browser`.
    pub const TOR_BROWSER: Icon = Icon::new(Style::Brands, "tor-browser", '\u{e838}', "\u{e838}");
    /// `fa-brands fa-trade-federation`.
    pub const TRADE_FEDERATION: Icon =
        Icon::new(Style::Brands, "trade-federation", '\u{f513}', "\u{f513}");
    /// `fa-brands fa-trello`.
    pub const TRELLO: Icon = Icon::new(Style::Brands, "trello", '\u{f181}', "\u{f181}");
    /// `fa-brands fa-tumblr`.
    pub const TUMBLR: Icon = Icon::new(Style::Brands, "tumblr", '\u{f173}', "\u{f173}");
    /// `fa-brands fa-tumblr-square`.
    pub const TUMBLR_SQUARE: Icon =
        Icon::new(Style::Brands, "tumblr-square", '\u{f174}', "\u{f174}");
    /// `fa-brands fa-twitch`.
    pub const TWITCH: Icon = Icon::new(Style::Brands, "twitch", '\u{f1e8}', "\u{f1e8}");
    /// `fa-brands fa-twitter`.
    pub const TWITTER: Icon = Icon::new(Style::Brands, "twitter", '\u{f099}', "\u{f099}");
    /// `fa-brands fa-twitter-square`.
    pub const TWITTER_SQUARE: Icon =
        Icon::new(Style::Brands, "twitter-square", '\u{f081}', "\u{f081}");
    /// `fa-brands fa-typescript`.
    pub const TYPESCRIPT: Icon = Icon::new(Style::Brands, "typescript", '\u{e840}', "\u{e840}");
    /// `fa-brands fa-typo3`.
    pub const TYPO3: Icon = Icon::new(Style::Brands, "typo3", '\u{f42b}', "\u{f42b}");
    /// `fa-brands fa-uber`.
    pub const UBER: Icon = Icon::new(Style::Brands, "uber", '\u{f402}', "\u{f402}");
    /// `fa-brands fa-ubuntu`.
    pub const UBUNTU: Icon = Icon::new(Style::Brands, "ubuntu", '\u{f7df}', "\u{f7df}");
    /// `fa-brands fa-uikit`.
    pub const UIKIT: Icon = Icon::new(Style::Brands, "uikit", '\u{f403}', "\u{f403}");
    /// `fa-brands fa-ultralytics`.
    pub const ULTRALYTICS: Icon = Icon::new(Style::Brands, "ultralytics", '\u{e86d}', "\u{e86d}");
    /// `fa-brands fa-ultralytics-hub`.
    pub const ULTRALYTICS_HUB: Icon =
        Icon::new(Style::Brands, "ultralytics-hub", '\u{e86e}', "\u{e86e}");
    /// `fa-brands fa-ultralytics-yolo`.
    pub const ULTRALYTICS_YOLO: Icon =
        Icon::new(Style::Brands, "ultralytics-yolo", '\u{e86f}', "\u{e86f}");
    /// `fa-brands fa-umbraco`.
    pub const UMBRACO: Icon = Icon::new(Style::Brands, "umbraco", '\u{f8e8}', "\u{f8e8}");
    /// `fa-brands fa-uncharted`.
    pub const UNCHARTED: Icon = Icon::new(Style::Brands, "uncharted", '\u{e084}', "\u{e084}");
    /// `fa-brands fa-uniregistry`.
    pub const UNIREGISTRY: Icon = Icon::new(Style::Brands, "uniregistry", '\u{f404}', "\u{f404}");
    /// `fa-brands fa-unison`.
    pub const UNISON: Icon = Icon::new(Style::Brands, "unison", '\u{e854}', "\u{e854}");
    /// `fa-brands fa-unity`.
    pub const UNITY: Icon = Icon::new(Style::Brands, "unity", '\u{e049}', "\u{e049}");
    /// `fa-brands fa-unreal-engine`.
    pub const UNREAL_ENGINE: Icon =
        Icon::new(Style::Brands, "unreal-engine", '\u{e85c}', "\u{e85c}");
    /// `fa-brands fa-unsplash`.
    pub const UNSPLASH: Icon = Icon::new(Style::Brands, "unsplash", '\u{e07c}', "\u{e07c}");
    /// `fa-brands fa-untappd`.
    pub const UNTAPPD: Icon = Icon::new(Style::Brands, "untappd", '\u{f405}', "\u{f405}");
    /// `fa-brands fa-ups`.
    pub const UPS: Icon = Icon::new(Style::Brands, "ups", '\u{f7e0}', "\u{f7e0}");
    /// `fa-brands fa-upwork`.
    pub const UPWORK: Icon = Icon::new(Style::Brands, "upwork", '\u{e641}', "\u{e641}");
    /// `fa-brands fa-usb`.
    pub const USB: Icon = Icon::new(Style::Brands, "usb", '\u{f287}', "\u{f287}");
    /// `fa-brands fa-usps`.
    pub const USPS: Icon = Icon::new(Style::Brands, "usps", '\u{f7e1}', "\u{f7e1}");
    /// `fa-brands fa-ussunnah`.
    pub const USSUNNAH: Icon = Icon::new(Style::Brands, "ussunnah", '\u{f407}', "\u{f407}");
    /// `fa-brands fa-vaadin`.
    pub const VAADIN: Icon = Icon::new(Style::Brands, "vaadin", '\u{f408}', "\u{f408}");
    /// `fa-brands fa-venmo`.
    pub const VENMO: Icon = Icon::new(Style::Brands, "venmo", '\u{e85a}', "\u{e85a}");
    /// `fa-brands fa-venmo-v`.
    pub const VENMO_V: Icon = Icon::new(Style::Brands, "venmo-v", '\u{e85b}', "\u{e85b}");
    /// `fa-brands fa-viacoin`.
    pub const VIACOIN: Icon = Icon::new(Style::Brands, "viacoin", '\u{f237}', "\u{f237}");
    /// `fa-brands fa-viadeo`.
    pub const VIADEO: Icon = Icon::new(Style::Brands, "viadeo", '\u{f2a9}', "\u{f2a9}");
    /// `fa-brands fa-viadeo-square`.
    pub const VIADEO_SQUARE: Icon =
        Icon::new(Style::Brands, "viadeo-square", '\u{f2aa}', "\u{f2aa}");
    /// `fa-brands fa-viber`.
    pub const VIBER: Icon = Icon::new(Style::Brands, "viber", '\u{f409}', "\u{f409}");
    /// `fa-brands fa-vim`.
    pub const VIM: Icon = Icon::new(Style::Brands, "vim", '\u{e88a}', "\u{e88a}");
    /// `fa-brands fa-vimeo`.
    pub const VIMEO: Icon = Icon::new(Style::Brands, "vimeo", '\u{f40a}', "\u{f40a}");
    /// `fa-brands fa-vimeo-square`.
    pub const VIMEO_SQUARE: Icon = Icon::new(Style::Brands, "vimeo-square", '\u{f194}', "\u{f194}");
    /// `fa-brands fa-vimeo-v`.
    pub const VIMEO_V: Icon = Icon::new(Style::Brands, "vimeo-v", '\u{f27d}', "\u{f27d}");
    /// `fa-brands fa-vine`.
    pub const VINE: Icon = Icon::new(Style::Brands, "vine", '\u{f1ca}', "\u{f1ca}");
    /// `fa-brands fa-visual-studio`.
    pub const VISUAL_STUDIO: Icon =
        Icon::new(Style::Brands, "visual-studio", '\u{e8be}', "\u{e8be}");
    /// `fa-brands fa-vk`.
    pub const VK: Icon = Icon::new(Style::Brands, "vk", '\u{f189}', "\u{f189}");
    /// `fa-brands fa-vnv`.
    pub const VNV: Icon = Icon::new(Style::Brands, "vnv", '\u{f40b}', "\u{f40b}");
    /// `fa-brands fa-vsco`.
    pub const VSCO: Icon = Icon::new(Style::Brands, "vsco", '\u{e7dd}', "\u{e7dd}");
    /// `fa-brands fa-vuejs`.
    pub const VUEJS: Icon = Icon::new(Style::Brands, "vuejs", '\u{f41f}', "\u{f41f}");
    /// `fa-brands fa-w3c`.
    pub const W3C: Icon = Icon::new(Style::Brands, "w3c", '\u{e7de}', "\u{e7de}");
    /// `fa-brands fa-watchman-monitoring`.
    pub const WATCHMAN_MONITORING: Icon =
        Icon::new(Style::Brands, "watchman-monitoring", '\u{e087}', "\u{e087}");
    /// `fa-brands fa-waze`.
    pub const WAZE: Icon = Icon::new(Style::Brands, "waze", '\u{f83f}', "\u{f83f}");
    /// `fa-brands fa-web-awesome`.
    pub const WEB_AWESOME: Icon = Icon::new(Style::Brands, "web-awesome", '\u{e682}', "\u{e682}");
    /// `fa-brands fa-webflow`.
    pub const WEBFLOW: Icon = Icon::new(Style::Brands, "webflow", '\u{e65c}', "\u{e65c}");
    /// `fa-brands fa-weebly`.
    pub const WEEBLY: Icon = Icon::new(Style::Brands, "weebly", '\u{f5cc}', "\u{f5cc}");
    /// `fa-brands fa-weibo`.
    pub const WEIBO: Icon = Icon::new(Style::Brands, "weibo", '\u{f18a}', "\u{f18a}");
    /// `fa-brands fa-weixin`.
    pub const WEIXIN: Icon = Icon::new(Style::Brands, "weixin", '\u{f1d7}', "\u{f1d7}");
    /// `fa-brands fa-whatsapp`.
    pub const WHATSAPP: Icon = Icon::new(Style::Brands, "whatsapp", '\u{f232}', "\u{f232}");
    /// `fa-brands fa-whatsapp-square`.
    pub const WHATSAPP_SQUARE: Icon =
        Icon::new(Style::Brands, "whatsapp-square", '\u{f40c}', "\u{f40c}");
    /// `fa-brands fa-whmcs`.
    pub const WHMCS: Icon = Icon::new(Style::Brands, "whmcs", '\u{f40d}', "\u{f40d}");
    /// `fa-brands fa-wikipedia-w`.
    pub const WIKIPEDIA_W: Icon = Icon::new(Style::Brands, "wikipedia-w", '\u{f266}', "\u{f266}");
    /// `fa-brands fa-windows`.
    pub const WINDOWS: Icon = Icon::new(Style::Brands, "windows", '\u{f17a}', "\u{f17a}");
    /// `fa-brands fa-wirsindhandwerk`.
    pub const WIRSINDHANDWERK: Icon =
        Icon::new(Style::Brands, "wirsindhandwerk", '\u{e2d0}', "\u{e2d0}");
    /// `fa-brands fa-wix`.
    pub const WIX: Icon = Icon::new(Style::Brands, "wix", '\u{f5cf}', "\u{f5cf}");
    /// `fa-brands fa-wizards-of-the-coast`.
    pub const WIZARDS_OF_THE_COAST: Icon = Icon::new(
        Style::Brands,
        "wizards-of-the-coast",
        '\u{f730}',
        "\u{f730}",
    );
    /// `fa-brands fa-wodu`.
    pub const WODU: Icon = Icon::new(Style::Brands, "wodu", '\u{e088}', "\u{e088}");
    /// `fa-brands fa-wolf-pack-battalion`.
    pub const WOLF_PACK_BATTALION: Icon =
        Icon::new(Style::Brands, "wolf-pack-battalion", '\u{f514}', "\u{f514}");
    /// `fa-brands fa-wordpress`.
    pub const WORDPRESS: Icon = Icon::new(Style::Brands, "wordpress", '\u{f19a}', "\u{f19a}");
    /// `fa-brands fa-wordpress-simple`.
    pub const WORDPRESS_SIMPLE: Icon =
        Icon::new(Style::Brands, "wordpress-simple", '\u{f411}', "\u{f411}");
    /// `fa-brands fa-wpbeginner`.
    pub const WPBEGINNER: Icon = Icon::new(Style::Brands, "wpbeginner", '\u{f297}', "\u{f297}");
    /// `fa-brands fa-wpexplorer`.
    pub const WPEXPLORER: Icon = Icon::new(Style::Brands, "wpexplorer", '\u{f2de}', "\u{f2de}");
    /// `fa-brands fa-wpforms`.
    pub const WPFORMS: Icon = Icon::new(Style::Brands, "wpforms", '\u{f298}', "\u{f298}");
    /// `fa-brands fa-wpressr`.
    pub const WPRESSR: Icon = Icon::new(Style::Brands, "wpressr", '\u{f3e4}', "\u{f3e4}");
    /// `fa-brands fa-wsh`.
    pub const WSH: Icon = Icon::new(Style::Brands, "wsh", '\u{e2d0}', "\u{e2d0}");
    /// `fa-brands fa-x-twitter`.
    pub const X_TWITTER: Icon = Icon::new(Style::Brands, "x-twitter", '\u{e61b}', "\u{e61b}");
    /// `fa-brands fa-xbox`.
    pub const XBOX: Icon = Icon::new(Style::Brands, "xbox", '\u{f412}', "\u{f412}");
    /// `fa-brands fa-xing`.
    pub const XING: Icon = Icon::new(Style::Brands, "xing", '\u{f168}', "\u{f168}");
    /// `fa-brands fa-xing-square`.
    pub const XING_SQUARE: Icon = Icon::new(Style::Brands, "xing-square", '\u{f169}', "\u{f169}");
    /// `fa-brands fa-xmpp`.
    pub const XMPP: Icon = Icon::new(Style::Brands, "xmpp", '\u{e864}', "\u{e864}");
    /// `fa-brands fa-xrp`.
    pub const XRP: Icon = Icon::new(Style::Brands, "xrp", '\u{e8ba}', "\u{e8ba}");
    /// `fa-brands fa-xrpl`.
    pub const XRPL: Icon = Icon::new(Style::Brands, "xrpl", '\u{e8bb}', "\u{e8bb}");
    /// `fa-brands fa-y-combinator`.
    pub const Y_COMBINATOR: Icon = Icon::new(Style::Brands, "y-combinator", '\u{f23b}', "\u{f23b}");
    /// `fa-brands fa-yahoo`.
    pub const YAHOO: Icon = Icon::new(Style::Brands, "yahoo", '\u{f19e}', "\u{f19e}");
    /// `fa-brands fa-yammer`.
    pub const YAMMER: Icon = Icon::new(Style::Brands, "yammer", '\u{f840}', "\u{f840}");
    /// `fa-brands fa-yandex`.
    pub const YANDEX: Icon = Icon::new(Style::Brands, "yandex", '\u{f413}', "\u{f413}");
    /// `fa-brands fa-yandex-international`.
    pub const YANDEX_INTERNATIONAL: Icon = Icon::new(
        Style::Brands,
        "yandex-international",
        '\u{f414}',
        "\u{f414}",
    );
    /// `fa-brands fa-yarn`.
    pub const YARN: Icon = Icon::new(Style::Brands, "yarn", '\u{f7e3}', "\u{f7e3}");
    /// `fa-brands fa-yelp`.
    pub const YELP: Icon = Icon::new(Style::Brands, "yelp", '\u{f1e9}', "\u{f1e9}");
    /// `fa-brands fa-yoast`.
    pub const YOAST: Icon = Icon::new(Style::Brands, "yoast", '\u{f2b1}', "\u{f2b1}");
    /// `fa-brands fa-youtube`.
    pub const YOUTUBE: Icon = Icon::new(Style::Brands, "youtube", '\u{f167}', "\u{f167}");
    /// `fa-brands fa-youtube-shorts`.
    pub const YOUTUBE_SHORTS: Icon =
        Icon::new(Style::Brands, "youtube-shorts", '\u{e8bc}', "\u{e8bc}");
    /// `fa-brands fa-youtube-square`.
    pub const YOUTUBE_SQUARE: Icon =
        Icon::new(Style::Brands, "youtube-square", '\u{f431}', "\u{f431}");
    /// `fa-brands fa-zhihu`.
    pub const ZHIHU: Icon = Icon::new(Style::Brands, "zhihu", '\u{f63f}', "\u{f63f}");
    /// `fa-brands fa-zoom`.
    pub const ZOOM: Icon = Icon::new(Style::Brands, "zoom", '\u{e87b}', "\u{e87b}");
    /// `fa-brands fa-zulip`.
    pub const ZULIP: Icon = Icon::new(Style::Brands, "zulip", '\u{e853}', "\u{e853}");

    /// Todos os ícones `fa-brands`, em ordem alfabética do nome.
    pub static ALL: [Icon; 609] = [
        _11TY,
        _42_GROUP,
        _500PX,
        A11Y_PROJECT,
        ACCESSIBLE_ICON,
        ACCUSOFT,
        ADN,
        ADVERSAL,
        AFFILIATETHEME,
        AIRBNB,
        ALGOLIA,
        ALIPAY,
        AMAZON,
        AMAZON_PAY,
        AMILIA,
        ANDROID,
        ANGELLIST,
        ANGRYCREATIVE,
        ANGULAR,
        APP_STORE,
        APP_STORE_IOS,
        APPER,
        APPLE,
        APPLE_PAY,
        ARCH_LINUX,
        ARTSTATION,
        ASYMMETRIK,
        ATLASSIAN,
        AUDIBLE,
        AUTOPREFIXER,
        AVIANEX,
        AVIATO,
        AWS,
        BANDCAMP,
        BATTLE_NET,
        BEHANCE,
        BEHANCE_SQUARE,
        BGG,
        BILIBILI,
        BIMOBJECT,
        BITBUCKET,
        BITCOIN,
        BITY,
        BLACK_TIE,
        BLACKBERRY,
        BLOGGER,
        BLOGGER_B,
        BLUESKY,
        BLUETOOTH,
        BLUETOOTH_B,
        BOARD_GAME_GEEK,
        BOOTSTRAP,
        BOTS,
        BRAVE,
        BRAVE_REVERSE,
        BTC,
        BUFFER,
        BUILD_AWESOME,
        BUROMOBELEXPERTE,
        BUY_N_LARGE,
        BUYSELLADS,
        CANADIAN_MAPLE_LEAF,
        CASH_APP,
        CC_AMAZON_PAY,
        CC_AMEX,
        CC_APPLE_PAY,
        CC_DINERS_CLUB,
        CC_DISCOVER,
        CC_JCB,
        CC_MASTERCARD,
        CC_PAYPAL,
        CC_STRIPE,
        CC_VISA,
        CENTERCODE,
        CENTOS,
        CHROME,
        CHROMECAST,
        CIRCLE_ZULIP,
        CLAUDE,
        CLOUDFLARE,
        CLOUDSCALE,
        CLOUDSMITH,
        CLOUDVERSIFY,
        CMPLID,
        CODEBERG,
        CODEPEN,
        CODIEPIE,
        CONFLUENCE,
        CONNECTDEVELOP,
        CONTAO,
        COPILOT,
        COTTON_BUREAU,
        CPANEL,
        CREATIVE_COMMONS,
        CREATIVE_COMMONS_BY,
        CREATIVE_COMMONS_NC,
        CREATIVE_COMMONS_NC_EU,
        CREATIVE_COMMONS_NC_JP,
        CREATIVE_COMMONS_ND,
        CREATIVE_COMMONS_PD,
        CREATIVE_COMMONS_PD_ALT,
        CREATIVE_COMMONS_REMIX,
        CREATIVE_COMMONS_SA,
        CREATIVE_COMMONS_SAMPLING,
        CREATIVE_COMMONS_SAMPLING_PLUS,
        CREATIVE_COMMONS_SHARE,
        CREATIVE_COMMONS_ZERO,
        CRITICAL_ROLE,
        CSS,
        CSS3,
        CSS3_ALT,
        CUTTLEFISH,
        D_AND_D,
        D_AND_D_BEYOND,
        DAILYMOTION,
        DART_LANG,
        DASHCUBE,
        DEBIAN,
        DEEZER,
        DELICIOUS,
        DEPLOYDOG,
        DESKPRO,
        DEV,
        DEVIANTART,
        DEVPOST,
        DHL,
        DIASPORA,
        DIGG,
        DIGITAL_OCEAN,
        DISCORD,
        DISCOURSE,
        DISQUS,
        DOCHUB,
        DOCKER,
        DOLIBARR,
        DRAFT2DIGITAL,
        DRIBBBLE,
        DRIBBBLE_SQUARE,
        DROPBOX,
        DRUPAL,
        DUOLINGO,
        DYALOG,
        EARLYBIRDS,
        EBAY,
        EDGE,
        EDGE_LEGACY,
        ELEMENTOR,
        ELEVENTY,
        ELLO,
        EMBER,
        EMPIRE,
        ENVIRA,
        ERLANG,
        ETHEREUM,
        ETSY,
        EVERNOTE,
        EXPEDITEDSSL,
        FACEBOOK,
        FACEBOOK_F,
        FACEBOOK_MESSENGER,
        FACEBOOK_SQUARE,
        FANTASY_FLIGHT_GAMES,
        FEDEX,
        FEDIVERSE,
        FEDORA,
        FIGMA,
        FILES_PINWHEEL,
        FIREFOX,
        FIREFOX_BROWSER,
        FIRST_ORDER,
        FIRST_ORDER_ALT,
        FIRSTDRAFT,
        FLICKR,
        FLIPBOARD,
        FLUTTER,
        FLY,
        FONT_AWESOME,
        FONT_AWESOME_ALT,
        FONT_AWESOME_FLAG,
        FONT_AWESOME_LOGO_FULL,
        FONTICONS,
        FONTICONS_FI,
        FORGEJO,
        FORT_AWESOME,
        FORT_AWESOME_ALT,
        FORUMBEE,
        FOURSQUARE,
        FREE_CODE_CAMP,
        FREEBSD,
        FULCRUM,
        GALACTIC_REPUBLIC,
        GALACTIC_SENATE,
        GET_POCKET,
        GG,
        GG_CIRCLE,
        GIT,
        GIT_ALT,
        GIT_SQUARE,
        GITEE,
        GITHUB,
        GITHUB_ALT,
        GITHUB_SQUARE,
        GITKRAKEN,
        GITLAB,
        GITLAB_SQUARE,
        GITTER,
        GLIDE,
        GLIDE_G,
        GLOBALEAKS,
        GOFORE,
        GOLANG,
        GOODREADS,
        GOODREADS_G,
        GOOGLE,
        GOOGLE_DRIVE,
        GOOGLE_PAY,
        GOOGLE_PLAY,
        GOOGLE_PLUS,
        GOOGLE_PLUS_G,
        GOOGLE_PLUS_SQUARE,
        GOOGLE_SCHOLAR,
        GOOGLE_WALLET,
        GRATIPAY,
        GRAV,
        GRIPFIRE,
        GRUNT,
        GUILDED,
        GULP,
        HACKER_NEWS,
        HACKER_NEWS_SQUARE,
        HACKERRANK,
        HASHNODE,
        HIPS,
        HIRE_A_HELPER,
        HIVE,
        HOOLI,
        HORNBILL,
        HOTJAR,
        HOUZZ,
        HTML5,
        HUBSPOT,
        HUGGING_FACE,
        IDEAL,
        IMDB,
        INNOSOFT,
        INSTAGRAM,
        INSTAGRAM_SQUARE,
        INSTALOD,
        INTERCOM,
        INTERNET_ARCHIVE,
        INTERNET_EXPLORER,
        INVISION,
        IOXHOST,
        ITCH_IO,
        ITUNES,
        ITUNES_NOTE,
        JAVA,
        JEDI_ORDER,
        JENKINS,
        JIRA,
        JOGET,
        JOOMLA,
        JS,
        JS_SQUARE,
        JSFIDDLE,
        JULIA,
        JXL,
        KAGGLE,
        KAKAO_TALK,
        KEYBASE,
        KEYCDN,
        KICKSTARTER,
        KICKSTARTER_K,
        KO_FI,
        KORVUE,
        KUBERNETES,
        LARAVEL,
        LASTFM,
        LASTFM_SQUARE,
        LEANPUB,
        LEETCODE,
        LESS,
        LETS_ENCRYPT,
        LETTERBOXD,
        LINE,
        LINKEDIN,
        LINKEDIN_IN,
        LINKTREE,
        LINODE,
        LINUX,
        LUMON,
        LUMON_DROP,
        LYFT,
        MAGENTO,
        MAILCHIMP,
        MANDALORIAN,
        MARKDOWN,
        MASTODON,
        MATRIX,
        MATTERMOST,
        MAXCDN,
        MDB,
        MEDAPPS,
        MEDIUM,
        MEDIUM_M,
        MEDRT,
        MEETUP,
        MEGAPORT,
        MENDELEY,
        META,
        MICROBLOG,
        MICROSOFT,
        MINTBIT,
        MIX,
        MIXCLOUD,
        MIXER,
        MIZUNI,
        MODX,
        MONERO,
        NAPSTER,
        NEOS,
        NEXTCLOUD,
        NFC_DIRECTIONAL,
        NFC_SYMBOL,
        NIMBLR,
        NODE,
        NODE_JS,
        NOTION,
        NPM,
        NS8,
        NUTRITIONIX,
        OBS_STUDIO,
        OBSIDIAN,
        OCTOPUS_DEPLOY,
        ODNOKLASSNIKI,
        ODNOKLASSNIKI_SQUARE,
        ODYSEE,
        OLD_REPUBLIC,
        OPENAI,
        OPENCART,
        OPENID,
        OPENSTREETMAP,
        OPENSUSE,
        OPERA,
        OPTIN_MONSTER,
        ORCID,
        OSI,
        PADLET,
        PAGE4,
        PAGELINES,
        PALFED,
        PANDORA,
        PATREON,
        PAYPAL,
        PERBYTE,
        PERISCOPE,
        PHABRICATOR,
        PHOENIX_FRAMEWORK,
        PHOENIX_SQUADRON,
        PHP,
        PIED_PIPER,
        PIED_PIPER_ALT,
        PIED_PIPER_HAT,
        PIED_PIPER_PP,
        PIED_PIPER_SQUARE,
        PINTEREST,
        PINTEREST_P,
        PINTEREST_SQUARE,
        PIX,
        PIXELFED,
        PIXIV,
        PLAYSTATION,
        POSTGRESQL,
        PRODUCT_HUNT,
        PUSHED,
        PYTHON,
        QQ,
        QUINSCAPE,
        QUORA,
        R_PROJECT,
        RASPBERRY_PI,
        RAVELRY,
        REACT,
        REACTEUROPE,
        README,
        REBEL,
        RED_RIVER,
        REDDIT,
        REDDIT_ALIEN,
        REDDIT_SQUARE,
        REDHAT,
        RENDACT,
        RENREN,
        REPLYD,
        RESEARCHGATE,
        RESOLVING,
        REV,
        ROBLOX_CREATOR_STUDIO,
        ROCKETCHAT,
        ROCKRMS,
        ROR,
        RUST,
        SAFARI,
        SALESFORCE,
        SASS,
        SCALEWAY,
        SCHLIX,
        SCREENPAL,
        SCRIBD,
        SEARCHENGIN,
        SELLCAST,
        SELLSY,
        SERVICESTACK,
        SHIRTSINBULK,
        SHOELACE,
        SHOPIFY,
        SHOPWARE,
        SIGNAL_MESSENGER,
        SIMPLYBUILT,
        SISTRIX,
        SITH,
        SITROX,
        SKETCH,
        SKYATLAS,
        SKYPE,
        SLACK,
        SLACK_HASH,
        SLIDESHARE,
        SNAPCHAT,
        SNAPCHAT_GHOST,
        SNAPCHAT_SQUARE,
        SOLANA,
        SOUNDCLOUD,
        SOURCETREE,
        SPACE_AWESOME,
        SPEAKAP,
        SPEAKER_DECK,
        SPOTIFY,
        SQUARE_BEHANCE,
        SQUARE_BLUESKY,
        SQUARE_BUILD_AWESOME_STROKE,
        SQUARE_DESKPRO,
        SQUARE_DRIBBBLE,
        SQUARE_FACEBOOK,
        SQUARE_FIGMA,
        SQUARE_FONT_AWESOME,
        SQUARE_FONT_AWESOME_STROKE,
        SQUARE_GIT,
        SQUARE_GITHUB,
        SQUARE_GITLAB,
        SQUARE_GOOGLE_PLUS,
        SQUARE_HACKER_NEWS,
        SQUARE_INSTAGRAM,
        SQUARE_JS,
        SQUARE_KICKSTARTER,
        SQUARE_LASTFM,
        SQUARE_LETTERBOXD,
        SQUARE_LINKEDIN,
        SQUARE_ODNOKLASSNIKI,
        SQUARE_PIED_PIPER,
        SQUARE_PINTEREST,
        SQUARE_REDDIT,
        SQUARE_SNAPCHAT,
        SQUARE_STEAM,
        SQUARE_THREADS,
        SQUARE_TUMBLR,
        SQUARE_TWITTER,
        SQUARE_UPWORK,
        SQUARE_VIADEO,
        SQUARE_VIMEO,
        SQUARE_WEB_AWESOME,
        SQUARE_WEB_AWESOME_STROKE,
        SQUARE_WHATSAPP,
        SQUARE_X_TWITTER,
        SQUARE_XING,
        SQUARE_YOUTUBE,
        SQUARESPACE,
        STACK_EXCHANGE,
        STACK_OVERFLOW,
        STACKPATH,
        STAYLINKED,
        STEAM,
        STEAM_SQUARE,
        STEAM_SYMBOL,
        STICKER_MULE,
        STORYBOOK,
        STRAVA,
        STRIPE,
        STRIPE_S,
        STUBBER,
        STUDIOVINARI,
        STUMBLEUPON,
        STUMBLEUPON_CIRCLE,
        SUBSTACK,
        SUPERPOWERS,
        SUPPLE,
        SUPPORTNOW,
        SUSE,
        SVELTE,
        SWIFT,
        SYMFONY,
        SYMFONYCASTS,
        TAILWIND_CSS,
        TEAMSPEAK,
        TELEGRAM,
        TELEGRAM_PLANE,
        TENCENT_WEIBO,
        TESLA,
        TEX,
        THE_RED_YETI,
        THEMECO,
        THEMEISLE,
        THINK_PEAKS,
        THREADS,
        THREEMA,
        TIDAL,
        TIKTOK,
        TOR_BROWSER,
        TRADE_FEDERATION,
        TRELLO,
        TUMBLR,
        TUMBLR_SQUARE,
        TWITCH,
        TWITTER,
        TWITTER_SQUARE,
        TYPESCRIPT,
        TYPO3,
        UBER,
        UBUNTU,
        UIKIT,
        ULTRALYTICS,
        ULTRALYTICS_HUB,
        ULTRALYTICS_YOLO,
        UMBRACO,
        UNCHARTED,
        UNIREGISTRY,
        UNISON,
        UNITY,
        UNREAL_ENGINE,
        UNSPLASH,
        UNTAPPD,
        UPS,
        UPWORK,
        USB,
        USPS,
        USSUNNAH,
        VAADIN,
        VENMO,
        VENMO_V,
        VIACOIN,
        VIADEO,
        VIADEO_SQUARE,
        VIBER,
        VIM,
        VIMEO,
        VIMEO_SQUARE,
        VIMEO_V,
        VINE,
        VISUAL_STUDIO,
        VK,
        VNV,
        VSCO,
        VUEJS,
        W3C,
        WATCHMAN_MONITORING,
        WAZE,
        WEB_AWESOME,
        WEBFLOW,
        WEEBLY,
        WEIBO,
        WEIXIN,
        WHATSAPP,
        WHATSAPP_SQUARE,
        WHMCS,
        WIKIPEDIA_W,
        WINDOWS,
        WIRSINDHANDWERK,
        WIX,
        WIZARDS_OF_THE_COAST,
        WODU,
        WOLF_PACK_BATTALION,
        WORDPRESS,
        WORDPRESS_SIMPLE,
        WPBEGINNER,
        WPEXPLORER,
        WPFORMS,
        WPRESSR,
        WSH,
        X_TWITTER,
        XBOX,
        XING,
        XING_SQUARE,
        XMPP,
        XRP,
        XRPL,
        Y_COMBINATOR,
        YAHOO,
        YAMMER,
        YANDEX,
        YANDEX_INTERNATIONAL,
        YARN,
        YELP,
        YOAST,
        YOUTUBE,
        YOUTUBE_SHORTS,
        YOUTUBE_SQUARE,
        ZHIHU,
        ZOOM,
        ZULIP,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_match_font_awesome_free() {
        assert_eq!(solid::ALL.len(), 2001);
        assert_eq!(regular::ALL.len(), 273);
        assert_eq!(brands::ALL.len(), 609);
    }

    #[test]
    fn constants_carry_name_style_and_glyph() {
        assert_eq!(solid::HOUSE.name(), "house");
        assert_eq!(solid::HOUSE.style(), Style::Solid);
        assert_eq!(solid::HOUSE.glyph(), '\u{f015}');
        assert_eq!(solid::HOUSE.text(), "\u{f015}");
        assert_eq!(solid::HOUSE.class(), "fa-solid fa-house");
        assert_eq!(solid::_0.glyph(), '0');
        assert_eq!(brands::_500PX.name(), "500px");
    }

    #[test]
    fn aliases_share_the_glyph_of_the_original() {
        assert_eq!(solid::AMBULANCE.glyph(), solid::TRUCK_MEDICAL.glyph());
    }
}
