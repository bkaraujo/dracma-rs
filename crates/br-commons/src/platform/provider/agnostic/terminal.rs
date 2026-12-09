use crate::platform::Dimension;

/// Bytes ANSI que repintam só as células `indices` de `buffer` (pontos de código, `dimension.width` por linha).
///
/// Posiciona o cursor com `ESC[linha;colunaH`, exceto para a célula seguinte da mesma linha. Índice fora do
/// buffer é ignorado; ponto de código inválido vira U+FFFD.
#[must_use]
pub fn render_cells(buffer: &[u32], dimension: Dimension, indices: &[usize]) -> Vec<u8> {
    let width = dimension.width;
    let mut out = Vec::with_capacity(indices.len() * 12);
    if width == 0 {
        return out;
    }
    let mut previous: Option<usize> = None;
    for &index in indices {
        let Some(&code) = buffer.get(index) else {
            continue;
        };
        if previous.is_none_or(|p| index != p + 1) || index % width == 0 {
            let (row, column) = (index / width + 1, index % width + 1);
            out.extend_from_slice(format!("\x1b[{row};{column}H").as_bytes());
        }
        let ch = char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER);
        let mut utf8 = [0u8; 4];
        out.extend_from_slice(ch.encode_utf8(&mut utf8).as_bytes());
        previous = Some(index);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIM: Dimension = Dimension {
        width: 4,
        height: 2,
    };

    fn cells(text: &str) -> Vec<u32> {
        text.chars().map(u32::from).collect()
    }

    #[test]
    fn moves_the_cursor_only_when_not_consecutive() {
        let buffer = cells("abcdefgh");
        let out = render_cells(&buffer, DIM, &[0, 1, 2, 6]);
        assert_eq!(String::from_utf8(out).unwrap(), "\x1b[1;1Habc\x1b[2;3Hg");
    }

    #[test]
    fn repositions_at_the_start_of_a_row_and_encodes_utf8() {
        let buffer = cells("abcdéfgh");
        let out = render_cells(&buffer, DIM, &[3, 4, 5]);
        assert_eq!(String::from_utf8(out).unwrap(), "\x1b[1;4Hd\x1b[2;1Héf");
    }

    #[test]
    fn empty_or_zero_width_renders_nothing() {
        assert!(render_cells(&cells("ab"), DIM, &[]).is_empty());
        assert!(render_cells(&cells("ab"), Dimension::default(), &[0]).is_empty());
    }
}
