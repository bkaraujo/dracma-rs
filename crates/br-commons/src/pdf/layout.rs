//! Dos caracteres posicionados às linhas de células.
//!
//! Mesma regra do `PdfCells` do Java sobre o PDFBox: os caracteres vão da esquerda para a direita; um vão maior que
//! [`GAP`] espaços abre uma nova célula, um menor é um espaço dentro dela.

use super::content::Char;
use super::{GAP, PdfCell, PdfLine};

/// Uma linha cabe numa faixa de alturas: tolerância, em fração do corpo da fonte.
const SAME_LINE: f64 = 0.4;

/// Um espaço medido a menos que isto (em fração do espaço da fonte) cola as letras sem espaço.
const WORD_GAP: f64 = 0.5;

fn round(value: f64) -> i32 {
    (value + 0.5).floor() as i32
}

pub(super) fn lines(mut chars: Vec<Char>) -> Vec<PdfLine> {
    chars.sort_by(|a, b| b.y.total_cmp(&a.y));
    let mut lines = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        let (reference, size) = (chars[at].y, chars[at].size.max(1.0));
        let mut end = at;
        while end < chars.len() && (chars[end].y - reference).abs() <= SAME_LINE * size {
            end += 1;
        }
        let mut row: Vec<&Char> = chars[at..end].iter().collect();
        row.sort_by(|a, b| a.x.total_cmp(&b.x));
        let line = cells(&row);
        if !line.cells.is_empty() {
            lines.push(line);
        }
        at = end;
    }
    lines
}

fn cells(row: &[&Char]) -> PdfLine {
    let mut cells: Vec<PdfCell> = Vec::new();
    // célula em curso: início, fim, texto, e o espaço da fonte da primeira letra
    let mut current: Option<(f64, f64, String, f64)> = None;
    let mut spaced = false;
    let mut previous: Option<&Char> = None;
    for &ch in row {
        // o mesmo caractere impresso duas vezes no mesmo lugar (negrito falso) vale uma só
        if let Some(last) = previous
            && last.text == ch.text
            && (ch.x - last.x).abs() <= (last.right - last.x).abs() / 3.0
            && (ch.y - last.y).abs() <= last.size / 3.0
        {
            continue;
        }
        previous = Some(ch);
        if ch.text.trim().is_empty() {
            spaced = true;
            continue;
        }
        match current.as_mut() {
            Some((_, right, text, space)) => {
                let gap = ch.x - *right;
                if gap > GAP * space.max(1.0) {
                    let (left, right, text, _) = current.take().unwrap_or_default();
                    cells.push(PdfCell {
                        left: round(left),
                        right: round(right),
                        text: text.trim().to_owned(),
                    });
                    current = Some((ch.x, ch.right, ch.text.clone(), ch.space));
                } else {
                    if spaced || gap > WORD_GAP * ch.space {
                        text.push(' ');
                    }
                    text.push_str(&ch.text);
                    *right = ch.right;
                }
            }
            None => current = Some((ch.x, ch.right, ch.text.clone(), ch.space)),
        }
        spaced = false;
    }
    if let Some((left, right, text, _)) = current {
        cells.push(PdfCell {
            left: round(left),
            right: round(right),
            text: text.trim().to_owned(),
        });
    }
    PdfLine { cells }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(text: &str, x: f64, y: f64) -> Vec<Char> {
        text.chars()
            .enumerate()
            .map(|(i, c)| Char {
                x: x + 5.0 * i as f64,
                right: x + 5.0 * (i as f64 + 1.0),
                y,
                size: 9.0,
                space: 2.5,
                text: c.to_string(),
            })
            .collect()
    }

    #[test]
    fn gaps_split_cells_and_lines_run_top_down() {
        let mut chars = word("Pix", 175.0, 700.0);
        chars.extend(word("ab", 40.0, 700.0));
        chars.extend(word("x", 40.0, 686.0));
        // "ab" termina em 50; "cd" começa a 53 (vão 3 > 0,5 espaço): espaço dentro da célula
        chars.extend(word("cd", 53.0, 700.0));
        let lines = lines(chars);
        let texts: Vec<Vec<&str>> = lines
            .iter()
            .map(|l| l.cells.iter().map(|c| c.text.as_str()).collect())
            .collect();
        assert_eq!(texts, [vec!["ab cd", "Pix"], vec!["x"]]);
        assert_eq!((lines[0].cells[0].left, lines[0].cells[0].right), (40, 63));
        assert_eq!(lines[0].cells[1].left, 175);
    }

    #[test]
    fn touching_letters_and_double_strikes() {
        let mut chars = word("ab", 10.0, 100.0);
        chars.extend(word("ab", 10.2, 100.0));
        chars.extend(word("c", 20.0, 100.0));
        let texts: Vec<String> = lines(chars).iter().map(PdfLine::text).collect();
        assert_eq!(texts, ["abc"]);
    }
}
