//! Fontes do PDF, só o necessário para o texto: de código de caractere para Unicode e para largura.
//!
//! Fontes simples (`Type1`, `TrueType`, `Type3`) e compostas (`Type0` com CID de 2 bytes). O Unicode vem de `ToUnicode`
//! quando existe; senão da codificação (`WinAnsi` por padrão, mais `Differences`). Sem `Widths`, valem as métricas das 14
//! fontes padrão (Helvetica exata em ASCII; Courier fixa; as demais aproximadas pela Helvetica).

use super::document::Document;
use super::object::{Dict, Obj, Parser};
use std::collections::HashMap;

pub(super) struct Font {
    composite: bool,
    /// Largura (milésimos de em) por código, em fontes simples.
    widths: HashMap<u32, f64>,
    default_width: f64,
    to_unicode: HashMap<u32, String>,
    encoding: Vec<Option<char>>,
    standard: Option<Standard>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Standard {
    Helvetica,
    Courier,
}

/// Um caractere mostrado: código, texto, largura em milésimos de em, e se vale como espaço de palavra (código 32 de 1 byte).
pub(super) struct Glyph {
    pub text: String,
    pub width: f64,
    pub word_space: bool,
}

impl Font {
    pub(super) fn load(document: &Document<'_>, dict: &Dict) -> Self {
        let subtype = document.get(dict, "Subtype");
        let composite = subtype.as_name() == Some("Type0");
        let base_name = match document.get(dict, "BaseFont") {
            Obj::Name(name) => name,
            _ => String::new(),
        };
        let mut font = Self {
            composite,
            widths: HashMap::new(),
            default_width: 0.0,
            to_unicode: HashMap::new(),
            encoding: windows_1252(),
            standard: standard_of(&base_name),
        };
        if let Obj::Stream(stream) = document.get(dict, "ToUnicode") {
            font.to_unicode = parse_to_unicode(&document.stream_bytes(&stream));
        }
        if composite {
            let descendant = match document.get(dict, "DescendantFonts") {
                Obj::Array(items) => items.first().map(|item| document.resolve(item)),
                _ => None,
            };
            if let Some(Obj::Dict(cid)) = descendant {
                font.default_width = document.get(&cid, "DW").as_f64().unwrap_or(1000.0);
                if let Obj::Array(w) = document.get(&cid, "W") {
                    font.cid_widths(document, &w);
                }
            }
        } else {
            let first = document.get(dict, "FirstChar").as_i64().unwrap_or(0).max(0) as u32;
            if let Obj::Array(widths) = document.get(dict, "Widths") {
                for (i, width) in widths.iter().enumerate() {
                    if let Some(width) = document.resolve(width).as_f64() {
                        font.widths.insert(first + i as u32, width);
                    }
                }
            }
            let descriptor = document.get(dict, "FontDescriptor");
            font.default_width = descriptor
                .as_dict()
                .and_then(|d| document.get(d, "MissingWidth").as_f64())
                .unwrap_or(0.0);
            font.apply_encoding(document, &document.get(dict, "Encoding"));
        }
        font
    }

    fn cid_widths(&mut self, document: &Document<'_>, w: &[Obj]) {
        let items: Vec<Obj> = w.iter().map(|item| document.resolve(item)).collect();
        let mut i = 0;
        while i < items.len() {
            let Some(first) = items[i].as_i64() else {
                i += 1;
                continue;
            };
            match items.get(i + 1) {
                Some(Obj::Array(list)) => {
                    for (k, width) in list.iter().enumerate() {
                        if let Some(width) = document.resolve(width).as_f64() {
                            self.widths.insert((first + k as i64) as u32, width);
                        }
                    }
                    i += 2;
                }
                Some(last) => {
                    if let (Some(last), Some(width)) =
                        (last.as_i64(), items.get(i + 2).and_then(Obj::as_f64))
                    {
                        for code in first..=last.min(first + 70_000) {
                            self.widths.insert(code as u32, width);
                        }
                    }
                    i += 3;
                }
                None => break,
            }
        }
    }

    fn apply_encoding(&mut self, document: &Document<'_>, encoding: &Obj) {
        let differences = match encoding {
            Obj::Name(_) => None,
            Obj::Dict(dict) => {
                if let Obj::Name(base) = document.get(dict, "BaseEncoding") {
                    self.set_base(&base);
                }
                Some(document.get(dict, "Differences"))
            }
            _ => None,
        };
        if let Obj::Name(base) = encoding {
            self.set_base(base);
        }
        if let Some(Obj::Array(items)) = differences {
            let mut code = 0usize;
            for item in items {
                match document.resolve(&item) {
                    Obj::Int(number) => code = number.max(0) as usize,
                    Obj::Name(name) => {
                        if code < 256 {
                            self.encoding[code] = glyph_char(&name);
                        }
                        code += 1;
                    }
                    _ => {}
                }
            }
        }
    }

    fn set_base(&mut self, name: &str) {
        if name == "StandardEncoding" || name == "MacRomanEncoding" {
            // aproximação: ASCII fica igual; o resto cai em Latin-1
            self.encoding = (0..256u32)
                .map(|c| char::from_u32(c).filter(|_| c >= 32))
                .collect();
        } else {
            self.encoding = windows_1252();
        }
    }

    /// Divide `bytes` nos caracteres que mostram.
    pub(super) fn glyphs(&self, bytes: &[u8]) -> Vec<Glyph> {
        if self.composite {
            return bytes
                .chunks(2)
                .map(|pair| {
                    let code = if pair.len() == 2 {
                        u32::from(pair[0]) << 8 | u32::from(pair[1])
                    } else {
                        u32::from(pair[0])
                    };
                    let text = self.to_unicode.get(&code).cloned().unwrap_or_else(|| {
                        char::from_u32(code).map(String::from).unwrap_or_default()
                    });
                    let width = self
                        .widths
                        .get(&code)
                        .copied()
                        .unwrap_or(self.default_width);
                    Glyph {
                        text,
                        width,
                        word_space: false,
                    }
                })
                .collect();
        }
        bytes
            .iter()
            .map(|&byte| {
                let code = u32::from(byte);
                let char = self.encoding[usize::from(byte)];
                let text = self
                    .to_unicode
                    .get(&code)
                    .cloned()
                    .unwrap_or_else(|| char.map(String::from).unwrap_or_default());
                let width = self
                    .widths
                    .get(&code)
                    .copied()
                    .or_else(|| self.standard_width(char))
                    .unwrap_or(self.default_width);
                Glyph {
                    text,
                    width,
                    word_space: byte == 32,
                }
            })
            .collect()
    }

    fn standard_width(&self, char: Option<char>) -> Option<f64> {
        let char = char?;
        match self.standard? {
            Standard::Courier => Some(600.0),
            Standard::Helvetica => Some(helvetica_width(char)),
        }
    }

    /// Largura do espaço em milésimos de em, ou 0 se a fonte não diz.
    pub(super) fn space_width(&self) -> f64 {
        if self.composite {
            for (code, text) in &self.to_unicode {
                if text == " " {
                    return self.widths.get(code).copied().unwrap_or(self.default_width);
                }
            }
            return 0.0;
        }
        self.widths
            .get(&32)
            .copied()
            .or_else(|| self.standard_width(Some(' ')))
            .unwrap_or(0.0)
    }
}

fn standard_of(base: &str) -> Option<Standard> {
    // "ABCDEF+Helvetica" são subconjuntos, com larguras próprias; só nomes puros valem
    let name = base.to_ascii_lowercase();
    if name.contains('+') {
        None
    } else if name.starts_with("courier") {
        Some(Standard::Courier)
    } else if ["helvetica", "arial", "times", "symbol", "zapf"]
        .iter()
        .any(|prefix| name.starts_with(prefix))
    {
        Some(Standard::Helvetica)
    } else {
        None
    }
}

/// Larguras da Helvetica (AFM) para ASCII; letras acentuadas valem pela letra base, o resto 556.
fn helvetica_width(char: char) -> f64 {
    const ASCII: [u16; 95] = [
        278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556,
        556, 556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722,
        722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722,
        667, 944, 667, 667, 611, 278, 278, 278, 469, 556, 333, 556, 556, 500, 556, 556, 278, 556,
        556, 222, 222, 500, 222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500,
        500, 334, 260, 334, 584,
    ];
    match char {
        ' '..='~' => f64::from(ASCII[char as usize - 32]),
        '\u{c0}'..='\u{c5}' => 667.0,
        '\u{c7}' => 722.0,
        '\u{c8}'..='\u{cb}' => 667.0,
        '\u{cc}'..='\u{cf}' => 278.0,
        '\u{d1}' => 722.0,
        '\u{d2}'..='\u{d6}' => 778.0,
        '\u{d9}'..='\u{dc}' => 722.0,
        '\u{e0}'..='\u{e5}' => 556.0,
        '\u{e7}' => 500.0,
        '\u{e8}'..='\u{eb}' => 556.0,
        '\u{ec}'..='\u{ef}' => 278.0,
        '\u{f1}' | '\u{f2}'..='\u{f6}' => 556.0,
        '\u{f9}'..='\u{fc}' => 556.0,
        '\u{a0}' => 278.0,
        _ => 556.0,
    }
}

fn windows_1252() -> Vec<Option<char>> {
    const HIGH: [char; 32] = [
        '€', '\0', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\0', 'Ž', '\0', '\0',
        '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\0', 'ž', 'Ÿ',
    ];
    (0..256u32)
        .map(|code| match code {
            0..=31 | 127 => None,
            0x80..=0x9f => Some(HIGH[(code - 0x80) as usize]).filter(|&c| c != '\0'),
            _ => char::from_u32(code),
        })
        .collect()
}

/// Nome de glifo (Adobe Glyph List, parte latina) para caractere.
fn glyph_char(name: &str) -> Option<char> {
    const LATIN1_A0: [&str; 32] = [
        "space",
        "exclamdown",
        "cent",
        "sterling",
        "currency",
        "yen",
        "brokenbar",
        "section",
        "dieresis",
        "copyright",
        "ordfeminine",
        "guillemotleft",
        "logicalnot",
        "hyphen",
        "registered",
        "macron",
        "degree",
        "plusminus",
        "twosuperior",
        "threesuperior",
        "acute",
        "mu",
        "paragraph",
        "periodcentered",
        "cedilla",
        "onesuperior",
        "ordmasculine",
        "guillemotright",
        "onequarter",
        "onehalf",
        "threequarters",
        "questiondown",
    ];
    const LATIN1_C0: [&str; 64] = [
        "Agrave",
        "Aacute",
        "Acircumflex",
        "Atilde",
        "Adieresis",
        "Aring",
        "AE",
        "Ccedilla",
        "Egrave",
        "Eacute",
        "Ecircumflex",
        "Edieresis",
        "Igrave",
        "Iacute",
        "Icircumflex",
        "Idieresis",
        "Eth",
        "Ntilde",
        "Ograve",
        "Oacute",
        "Ocircumflex",
        "Otilde",
        "Odieresis",
        "multiply",
        "Oslash",
        "Ugrave",
        "Uacute",
        "Ucircumflex",
        "Udieresis",
        "Yacute",
        "Thorn",
        "germandbls",
        "agrave",
        "aacute",
        "acircumflex",
        "atilde",
        "adieresis",
        "aring",
        "ae",
        "ccedilla",
        "egrave",
        "eacute",
        "ecircumflex",
        "edieresis",
        "igrave",
        "iacute",
        "icircumflex",
        "idieresis",
        "eth",
        "ntilde",
        "ograve",
        "oacute",
        "ocircumflex",
        "otilde",
        "odieresis",
        "divide",
        "oslash",
        "ugrave",
        "uacute",
        "ucircumflex",
        "udieresis",
        "yacute",
        "thorn",
        "ydieresis",
    ];
    const ASCII_NAMES: [(&str, char); 33] = [
        ("space", ' '),
        ("exclam", '!'),
        ("quotedbl", '"'),
        ("numbersign", '#'),
        ("dollar", '$'),
        ("percent", '%'),
        ("ampersand", '&'),
        ("quotesingle", '\''),
        ("parenleft", '('),
        ("parenright", ')'),
        ("asterisk", '*'),
        ("plus", '+'),
        ("comma", ','),
        ("hyphen", '-'),
        ("minus", '-'),
        ("period", '.'),
        ("slash", '/'),
        ("colon", ':'),
        ("semicolon", ';'),
        ("less", '<'),
        ("equal", '='),
        ("greater", '>'),
        ("question", '?'),
        ("at", '@'),
        ("bracketleft", '['),
        ("backslash", '\\'),
        ("bracketright", ']'),
        ("asciicircum", '^'),
        ("underscore", '_'),
        ("grave", '`'),
        ("braceleft", '{'),
        ("bar", '|'),
        ("braceright", '}'),
    ];
    const OTHER: [(&str, char); 24] = [
        ("asciitilde", '~'),
        ("bullet", '•'),
        ("endash", '–'),
        ("emdash", '—'),
        ("quoteleft", '‘'),
        ("quoteright", '’'),
        ("quotedblleft", '“'),
        ("quotedblright", '”'),
        ("quotesinglbase", '‚'),
        ("quotedblbase", '„'),
        ("ellipsis", '…'),
        ("Euro", '€'),
        ("trademark", '™'),
        ("fi", 'ﬁ'),
        ("fl", 'ﬂ'),
        ("dagger", '†'),
        ("daggerdbl", '‡'),
        ("florin", 'ƒ'),
        ("perthousand", '‰'),
        ("OE", 'Œ'),
        ("oe", 'œ'),
        ("Scaron", 'Š'),
        ("scaron", 'š'),
        ("Zcaron", 'Ž'),
    ];
    const DIGITS: [&str; 10] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
    ];
    let mut chars = name.chars();
    if let (Some(only), None) = (chars.next(), chars.next())
        && only.is_ascii_alphabetic()
    {
        return Some(only);
    }
    if let Some(digit) = DIGITS.iter().position(|&n| n == name) {
        return char::from_digit(digit as u32, 10);
    }
    if let Some(hex) = name.strip_prefix("uni").filter(|h| h.len() == 4)
        && let Ok(code) = u32::from_str_radix(hex, 16)
    {
        return char::from_u32(code);
    }
    if let Some(index) = LATIN1_A0.iter().position(|&n| n == name) {
        return char::from_u32(0xa0 + index as u32);
    }
    if let Some(index) = LATIN1_C0.iter().position(|&n| n == name) {
        return char::from_u32(0xc0 + index as u32);
    }
    ASCII_NAMES
        .iter()
        .chain(OTHER.iter())
        .find(|(n, _)| *n == name)
        .map(|&(_, c)| c)
        .or(match name {
            "zcaron" => Some('ž'),
            "Ydieresis" => Some('Ÿ'),
            "circumflex" => Some('ˆ'),
            "tilde" => Some('˜'),
            _ => None,
        })
}

/// Lê um `ToUnicode`: `bfchar` e `bfrange`.
fn parse_to_unicode(data: &[u8]) -> HashMap<u32, String> {
    fn code(bytes: &[u8]) -> u32 {
        bytes.iter().fold(0u32, |acc, &b| acc << 8 | u32::from(b))
    }
    fn text(bytes: &[u8]) -> String {
        let units: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_be_bytes(*pair))
            .collect();
        String::from_utf16_lossy(&units)
    }
    let mut map = HashMap::new();
    let mut parser = Parser::new(data, 0, false);
    let mut operands: Vec<Obj> = Vec::new();
    while let Some(token) = parser.parse() {
        match token {
            Obj::Op(op) => {
                match op.as_str() {
                    "endbfchar" => {
                        for pair in operands.chunks(2) {
                            if let [Obj::Str(from), Obj::Str(to)] = pair {
                                map.insert(code(from), text(to));
                            }
                        }
                    }
                    "endbfrange" => {
                        let mut i = 0;
                        while i + 2 < operands.len() {
                            if let (Obj::Str(lo), Obj::Str(hi)) = (&operands[i], &operands[i + 1]) {
                                let (lo, hi) = (code(lo), code(hi));
                                match &operands[i + 2] {
                                    Obj::Str(start) => {
                                        let base = text(start);
                                        for offset in 0..=hi.saturating_sub(lo).min(65_535) {
                                            let mut chars: Vec<char> = base.chars().collect();
                                            if let Some(last) = chars.last_mut() {
                                                *last = char::from_u32(*last as u32 + offset)
                                                    .unwrap_or(*last);
                                            }
                                            map.insert(lo + offset, chars.into_iter().collect());
                                        }
                                    }
                                    Obj::Array(list) => {
                                        for (offset, item) in list.iter().enumerate() {
                                            if let Obj::Str(to) = item {
                                                map.insert(lo + offset as u32, text(to));
                                            }
                                        }
                                    }
                                    _ => {}
                                }
                            }
                            i += 3;
                        }
                    }
                    _ => {}
                }
                operands.clear();
            }
            other => operands.push(other),
        }
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_unicode_chars_and_ranges() {
        let cmap = b"1 beginbfchar <01> <0041> <02> <00E9> endbfchar \
                     2 beginbfrange <10> <12> <0061> <20> <21> [<0058> <D83DDE00>] endbfrange";
        let map = parse_to_unicode(cmap);
        assert_eq!(map[&1], "A");
        assert_eq!(map[&2], "é");
        assert_eq!((map[&0x10].as_str(), map[&0x12].as_str()), ("a", "c"));
        assert_eq!(
            (map[&0x20].as_str(), map[&0x21].as_str()),
            ("X", "\u{1f600}")
        );
    }

    #[test]
    fn glyph_names() {
        assert_eq!(glyph_char("A"), Some('A'));
        assert_eq!(glyph_char("eacute"), Some('é'));
        assert_eq!(glyph_char("Ccedilla"), Some('Ç'));
        assert_eq!(glyph_char("sterling"), Some('£'));
        assert_eq!(glyph_char("uni20AC"), Some('€'));
        assert_eq!(glyph_char("seven"), Some('7'));
        assert_eq!(glyph_char("g23"), None);
    }

    #[test]
    fn standard_metrics() {
        assert_eq!(helvetica_width('A'), 667.0);
        assert_eq!(helvetica_width(' '), 278.0);
        assert_eq!(helvetica_width('~'), 584.0);
        assert_eq!(standard_of("Helvetica-Bold"), Some(Standard::Helvetica));
        assert_eq!(standard_of("ABCDEF+Helvetica"), None);
        assert_eq!(windows_1252()[0x80], Some('€'));
        assert_eq!(windows_1252()[0xe9], Some('é'));
    }
}
