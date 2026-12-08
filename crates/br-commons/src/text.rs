//! Normalização de texto para comparação (`br.commons.text.TextNormalizer`).
//!
//! O Java fazia NFKD completo e removia `\p{M}`. Sem tabelas Unicode na `std`, a decomposição aqui cobre o que
//! textos em português e extratos bancários usam: latim 1 e latim estendido A, ligaduras (`ﬁ`), sobrescritos e
//! subscritos, formas de largura total, espaços especiais, `™` e `…`; e remove os blocos de marcas combinantes.
//! Fora disso o caractere fica como está.

/// `text` sem acentos, em maiúsculas, com cada sequência de espaços (`[ \t\n\x0B\f\r]`) reduzida a um e sem
/// espaços nas pontas.
pub fn normalize(text: &str) -> String {
    let mut decomposed = String::with_capacity(text.len());
    for c in text.chars() {
        decompose(c, &mut decomposed);
    }
    let upper = decomposed.to_uppercase();

    let mut out = String::with_capacity(upper.len());
    let mut space = false;
    for c in upper.chars() {
        if matches!(c, ' ' | '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r') {
            space = true;
            continue;
        }
        if space && !out.is_empty() {
            out.push(' ');
        }
        space = false;
        out.push(c);
    }
    out.trim().to_owned()
}

fn is_mark(c: char) -> bool {
    matches!(c,
        '\u{0300}'..='\u{036F}'
        | '\u{1AB0}'..='\u{1AFF}'
        | '\u{1DC0}'..='\u{1DFF}'
        | '\u{20D0}'..='\u{20FF}'
        | '\u{FE20}'..='\u{FE2F}')
}

/// Base de U+00C0..=U+00FF; `-` quando não decompõe.
const LATIN_1: &str = concat!(
    "AAAAAA-CEEEEIIII",
    "-NOOOOO--UUUUY--",
    "aaaaaa-ceeeeiiii",
    "-nooooo--uuuuy-y"
);

/// Base de U+0100..=U+017F; `-` quando não decompõe ou decompõe em mais de um caractere.
const LATIN_EXTENDED_A: &str = concat!(
    "AaAaAaCcCcCcCcDd",
    "--EeEeEeEeEeGgGg",
    "GgGgHh--IiIiIiIi",
    "I---JjKk-LlLlLl-",
    "---NnNnNn---OoOo",
    "Oo--RrRrRrSsSsSs",
    "SsTtTt--UuUuUuUu",
    "UuUuWwYyYZzZzZzs",
);

fn push_str(out: &mut String, text: &str) {
    out.push_str(text);
}

fn decompose(c: char, out: &mut String) {
    let code = u32::from(c);
    if is_mark(c) {
        return;
    }
    let base = match code {
        0xC0..=0xFF => LATIN_1.as_bytes().get((code - 0xC0) as usize).copied(),
        0x100..=0x17F => LATIN_EXTENDED_A
            .as_bytes()
            .get((code - 0x100) as usize)
            .copied(),
        _ => None,
    };
    if let Some(base) = base.filter(|&b| b != b'-') {
        out.push(char::from(base));
        return;
    }
    match c {
        '\u{A0}' | '\u{2000}'..='\u{200A}' | '\u{202F}' | '\u{205F}' | '\u{3000}' => out.push(' '),
        '\u{A8}' | '\u{AF}' | '\u{B4}' | '\u{B8}' => out.push(' '),
        '\u{AA}' => out.push('a'),
        '\u{BA}' => out.push('o'),
        '\u{B2}' => out.push('2'),
        '\u{B3}' => out.push('3'),
        '\u{B9}' => out.push('1'),
        '\u{B5}' => out.push('\u{3BC}'),
        '\u{BC}' => push_str(out, "1\u{2044}4"),
        '\u{BD}' => push_str(out, "1\u{2044}2"),
        '\u{BE}' => push_str(out, "3\u{2044}4"),
        '\u{132}' => push_str(out, "IJ"),
        '\u{133}' => push_str(out, "ij"),
        '\u{13F}' => push_str(out, "L\u{B7}"),
        '\u{140}' => push_str(out, "l\u{B7}"),
        '\u{149}' => push_str(out, "\u{2BC}n"),
        '\u{2026}' => push_str(out, "..."),
        '\u{2122}' => push_str(out, "TM"),
        '\u{2070}' => out.push('0'),
        '\u{2071}' => out.push('i'),
        '\u{2074}'..='\u{2079}' => out.push(char::from(b'4' + (code - 0x2074) as u8)),
        '\u{2080}'..='\u{2089}' => out.push(char::from(b'0' + (code - 0x2080) as u8)),
        '\u{FB00}' => push_str(out, "ff"),
        '\u{FB01}' => push_str(out, "fi"),
        '\u{FB02}' => push_str(out, "fl"),
        '\u{FB03}' => push_str(out, "ffi"),
        '\u{FB04}' => push_str(out, "ffl"),
        '\u{FB05}' | '\u{FB06}' => push_str(out, "st"),
        '\u{FF01}'..='\u{FF5E}' => out.push(char::from_u32(code - 0xFEE0).unwrap_or(c)),
        _ => out.push(c),
    }
}

#[cfg(test)]
mod tests {
    use super::normalize;

    #[test]
    fn removes_accents_case_and_repeated_spaces() {
        assert_eq!(normalize("  Açaí   da\tPraça "), "ACAI DA PRACA");
        assert_eq!(normalize("ﬁ ²"), "FI 2");
        assert_eq!(normalize("   "), "");
    }

    #[test]
    fn decomposes_latin_and_compatibility_forms() {
        assert_eq!(normalize("São João, Ñandú, Łódź"), "SAO JOAO, NANDU, ŁODZ");
        assert_eq!(normalize("Ａｂｃ\u{A0}x"), "ABC X");
        assert_eq!(normalize("e\u{301}"), "E");
        assert_eq!(normalize("straße"), "STRASSE");
        assert_eq!(normalize("Ĳ ½"), "IJ 1\u{2044}2");
    }
}
