//! Interpretador dos fluxos de conteúdo de página: só o que posiciona e mostra texto.

use super::document::{Document, Page};
use super::font::Font;
use super::object::{Dict, Obj, Parser, is_space};
use std::collections::HashMap;
use std::rc::Rc;

/// Um caractere posicionado na página, em pontos a partir do canto inferior esquerdo da caixa de corte.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Char {
    pub x: f64,
    pub right: f64,
    pub y: f64,
    pub size: f64,
    /// Largura de um espaço da fonte, na mesma escala de `x`.
    pub space: f64,
    pub text: String,
}

type Matrix = [f64; 6];

const IDENTITY: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
const MAX_CHARS: usize = 4_000_000;
const MAX_FORM_DEPTH: usize = 8;

/// `a` seguido de `b` (vetores linha, como no PDF).
fn multiply(a: Matrix, b: Matrix) -> Matrix {
    [
        a[0] * b[0] + a[1] * b[2],
        a[0] * b[1] + a[1] * b[3],
        a[2] * b[0] + a[3] * b[2],
        a[2] * b[1] + a[3] * b[3],
        a[4] * b[0] + a[5] * b[2] + b[4],
        a[4] * b[1] + a[5] * b[3] + b[5],
    ]
}

#[derive(Clone)]
struct State {
    ctm: Matrix,
    font: Option<Rc<Font>>,
    size: f64,
    char_space: f64,
    word_space: f64,
    scale: f64,
    leading: f64,
    rise: f64,
}

pub(super) struct Interpreter<'d, 'a> {
    document: &'d Document<'a>,
    fonts: HashMap<u32, Rc<Font>>,
    chars: Vec<Char>,
    origin: (f64, f64),
}

impl<'d, 'a> Interpreter<'d, 'a> {
    pub(super) fn new(document: &'d Document<'a>) -> Self {
        Self {
            document,
            fonts: HashMap::new(),
            chars: Vec::new(),
            origin: (0.0, 0.0),
        }
    }

    /// Os caracteres de `page`.
    pub(super) fn page(&mut self, page: &Page) -> Vec<Char> {
        self.chars.clear();
        self.origin = page.origin;
        let mut content = Vec::new();
        for part in &page.contents {
            if let Obj::Stream(stream) = self.document.resolve(part) {
                content.extend_from_slice(&self.document.stream_bytes(&stream));
                content.push(b'\n');
            }
        }
        let state = State {
            ctm: IDENTITY,
            font: None,
            size: 0.0,
            char_space: 0.0,
            word_space: 0.0,
            scale: 1.0,
            leading: 0.0,
            rise: 0.0,
        };
        self.run(&content, &page.resources, state, 0);
        std::mem::take(&mut self.chars)
    }

    fn font(&mut self, resources: &Dict, name: &str) -> Option<Rc<Font>> {
        let fonts = self.document.get(resources, "Font");
        let entry = fonts.as_dict()?.get(name)?;
        let number = if let Obj::Ref(number, _) = entry {
            Some(*number)
        } else {
            None
        };
        if let Some(font) = number.and_then(|n| self.fonts.get(&n)) {
            return Some(Rc::clone(font));
        }
        let Obj::Dict(dict) = self.document.resolve(entry) else {
            return None;
        };
        let font = Rc::new(Font::load(self.document, &dict));
        if let Some(number) = number {
            self.fonts.insert(number, Rc::clone(&font));
        }
        Some(font)
    }

    fn run(&mut self, data: &[u8], resources: &Dict, initial: State, depth: usize) {
        let mut parser = Parser::new(data, 0, false);
        let mut operands: Vec<Obj> = Vec::new();
        let mut state = initial;
        let mut stack: Vec<State> = Vec::new();
        let (mut tm, mut tlm) = (IDENTITY, IDENTITY);
        let number =
            |operands: &[Obj], at: usize| operands.get(at).and_then(Obj::as_f64).unwrap_or(0.0);
        while let Some(token) = parser.parse() {
            let Obj::Op(op) = token else {
                if operands.len() < 64 {
                    operands.push(token);
                }
                continue;
            };
            match op.as_str() {
                "q" => stack.push(state.clone()),
                "Q" => {
                    if let Some(previous) = stack.pop() {
                        state = previous;
                    }
                }
                "cm" => {
                    let m: Matrix = std::array::from_fn(|i| number(&operands, i));
                    state.ctm = multiply(m, state.ctm);
                }
                "BT" => (tm, tlm) = (IDENTITY, IDENTITY),
                "Tf" => {
                    if let Some(name) = operands.first().and_then(Obj::as_name) {
                        state.font = self.font(resources, name);
                    }
                    state.size = number(&operands, 1);
                }
                "Tc" => state.char_space = number(&operands, 0),
                "Tw" => state.word_space = number(&operands, 0),
                "Tz" => state.scale = number(&operands, 0) / 100.0,
                "TL" => state.leading = number(&operands, 0),
                "Ts" => state.rise = number(&operands, 0),
                "Td" | "TD" => {
                    let (tx, ty) = (number(&operands, 0), number(&operands, 1));
                    if op == "TD" {
                        state.leading = -ty;
                    }
                    tlm = multiply([1.0, 0.0, 0.0, 1.0, tx, ty], tlm);
                    tm = tlm;
                }
                "Tm" => {
                    tlm = std::array::from_fn(|i| number(&operands, i));
                    tm = tlm;
                }
                "T*" => {
                    tlm = multiply([1.0, 0.0, 0.0, 1.0, 0.0, -state.leading], tlm);
                    tm = tlm;
                }
                "Tj" => {
                    if let Some(Obj::Str(bytes)) = operands.first() {
                        self.show(bytes, &state, &mut tm);
                    }
                }
                "'" | "\"" => {
                    if op == "\"" {
                        state.word_space = number(&operands, 0);
                        state.char_space = number(&operands, 1);
                    }
                    tlm = multiply([1.0, 0.0, 0.0, 1.0, 0.0, -state.leading], tlm);
                    tm = tlm;
                    if let Some(Obj::Str(bytes)) = operands.last() {
                        self.show(bytes, &state, &mut tm);
                    }
                }
                "TJ" => {
                    if let Some(Obj::Array(items)) = operands.first() {
                        for item in items {
                            match item {
                                Obj::Str(bytes) => self.show(bytes, &state, &mut tm),
                                other => {
                                    if let Some(adjust) = other.as_f64() {
                                        let shift = -adjust / 1000.0 * state.size * state.scale;
                                        tm = multiply([1.0, 0.0, 0.0, 1.0, shift, 0.0], tm);
                                    }
                                }
                            }
                        }
                    }
                }
                "Do" => {
                    if depth < MAX_FORM_DEPTH
                        && let Some(name) = operands.first().and_then(Obj::as_name)
                    {
                        self.form(resources, name, &state, depth);
                    }
                }
                "BI" => {
                    // imagem em linha: pula até o "EI" depois de "ID"
                    while let Some(next) = parser.parse() {
                        if next == Obj::Op("ID".into()) {
                            skip_inline_image(&mut parser);
                            break;
                        }
                    }
                }
                _ => {}
            }
            operands.clear();
            if self.chars.len() > MAX_CHARS {
                return;
            }
        }
    }

    fn form(&mut self, resources: &Dict, name: &str, state: &State, depth: usize) {
        let xobjects = self.document.get(resources, "XObject");
        let Some(entry) = xobjects.as_dict().and_then(|d| d.get(name)) else {
            return;
        };
        let Obj::Stream(stream) = self.document.resolve(entry) else {
            return;
        };
        if self.document.get(&stream.dict, "Subtype").as_name() != Some("Form") {
            return;
        }
        let matrix: Matrix = match self.document.get(&stream.dict, "Matrix") {
            Obj::Array(items) if items.len() == 6 => {
                std::array::from_fn(|i| self.document.resolve(&items[i]).as_f64().unwrap_or(0.0))
            }
            _ => IDENTITY,
        };
        let inner = self.document.get(&stream.dict, "Resources");
        let inner_resources = inner.as_dict().unwrap_or(resources).clone();
        let mut next = state.clone();
        next.ctm = multiply(matrix, state.ctm);
        let data = self.document.stream_bytes(&stream);
        self.run(&data, &inner_resources, next, depth + 1);
    }

    fn show(&mut self, bytes: &[u8], state: &State, tm: &mut Matrix) {
        let Some(font) = &state.font else { return };
        let font_space = font.space_width();
        for glyph in font.glyphs(bytes) {
            let width = glyph.width / 1000.0;
            let trm = multiply(
                [
                    state.size * state.scale,
                    0.0,
                    0.0,
                    state.size,
                    0.0,
                    state.rise,
                ],
                multiply(*tm, state.ctm),
            );
            if !glyph.text.is_empty() {
                let space = if font_space > 0.0 {
                    font_space / 1000.0
                } else {
                    0.25
                } * trm[0].abs();
                self.chars.push(Char {
                    x: trm[4] - self.origin.0,
                    right: trm[4] - self.origin.0 + width * trm[0],
                    y: trm[5] - self.origin.1,
                    size: (trm[2] * trm[2] + trm[3] * trm[3]).sqrt(),
                    space,
                    text: glyph.text,
                });
            }
            let advance = (width * state.size
                + state.char_space
                + if glyph.word_space {
                    state.word_space
                } else {
                    0.0
                })
                * state.scale;
            *tm = multiply([1.0, 0.0, 0.0, 1.0, advance, 0.0], *tm);
        }
    }
}

/// Depois de `ID`: pula os dados da imagem até o `EI`.
fn skip_inline_image(parser: &mut Parser<'_>) {
    let data = parser.data;
    let mut at = parser.pos + 1;
    while at + 1 < data.len() {
        if data[at] == b'E'
            && data[at + 1] == b'I'
            && is_space(data[at - 1])
            && data.get(at + 2).is_none_or(|&b| is_space(b))
        {
            parser.pos = at + 2;
            return;
        }
        at += 1;
    }
    parser.pos = data.len();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrices_compose_in_pdf_order() {
        let translate = [1.0, 0.0, 0.0, 1.0, 10.0, 20.0];
        let scale = [2.0, 0.0, 0.0, 3.0, 0.0, 0.0];
        assert_eq!(multiply(translate, scale), [2.0, 0.0, 0.0, 3.0, 20.0, 60.0]);
        assert_eq!(multiply(scale, translate), [2.0, 0.0, 0.0, 3.0, 10.0, 20.0]);
    }

    #[test]
    fn inline_images_are_skipped() {
        let data = b"BI /W 1 /H 1 ID \x01EI\x02 EI Q";
        let mut parser = Parser::new(data, 0, false);
        while let Some(token) = parser.parse() {
            if token == Obj::Op("ID".into()) {
                break;
            }
        }
        skip_inline_image(&mut parser);
        assert_eq!(parser.parse(), Some(Obj::Op("Q".into())));
    }
}
