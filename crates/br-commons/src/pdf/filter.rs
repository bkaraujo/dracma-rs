//! Filtros de fluxo do PDF: `FlateDecode`, `LZWDecode`, `ASCIIHexDecode`, `ASCII85Decode`, `RunLengthDecode` e os preditores PNG/TIFF.
//!
//! Filtros de imagem (`DCTDecode`, `JPXDecode`, `CCITTFaxDecode`, `JBIG2Decode`) não são decodificados: o fluxo devolve vazio.

use super::object::{Dict, Obj};
use crate::inflate;

/// Aplica a cadeia de filtros do dicionário `dict` aos bytes `data`.
///
/// `resolve` dá o valor direto de um objeto (para `/Filter` indireto).
pub(super) fn decode(dict: &Dict, data: Vec<u8>, resolve: &dyn Fn(&Obj) -> Obj) -> Vec<u8> {
    let filters = list(dict, "Filter", "F", resolve);
    let parms = list(dict, "DecodeParms", "DP", resolve);
    let mut data = data;
    for (index, filter) in filters.iter().enumerate() {
        let Some(name) = filter.as_name() else {
            continue;
        };
        let params = parms
            .get(index)
            .and_then(Obj::as_dict)
            .cloned()
            .unwrap_or_default();
        data = match name {
            "FlateDecode" | "Fl" => predictor(flate(&data), &params, resolve),
            "LZWDecode" | "LZW" => predictor(
                lzw(
                    &data,
                    params.get("EarlyChange").and_then(Obj::as_i64) != Some(0),
                ),
                &params,
                resolve,
            ),
            "ASCIIHexDecode" | "AHx" => ascii_hex(&data),
            "ASCII85Decode" | "A85" => ascii85(&data),
            "RunLengthDecode" | "RL" => run_length(&data),
            "Crypt" => data,
            _ => Vec::new(),
        };
    }
    data
}

fn list(dict: &Dict, long: &str, short: &str, resolve: &dyn Fn(&Obj) -> Obj) -> Vec<Obj> {
    let value = dict.get(long).or_else(|| dict.get(short)).map(resolve);
    match value {
        Some(Obj::Array(items)) => items.iter().map(resolve).collect(),
        Some(Obj::Null) | None => Vec::new(),
        Some(single) => vec![single],
    }
}

/// zlib tolerante: o que saiu antes de um erro vale; o Adler-32 não é conferido.
fn flate(data: &[u8]) -> Vec<u8> {
    // espaço em branco antes do cabeçalho aparece em arquivos mal gerados
    let start = data
        .iter()
        .position(|&b| !super::object::is_space(b))
        .unwrap_or(0);
    let (out, result) = inflate::zlib_partial(&data[start..], false);
    if result.is_err() && out.is_empty() {
        // sem cabeçalho zlib: tenta DEFLATE cru
        return inflate::inflate_partial(&data[start..]).0;
    }
    out
}

fn ascii_hex(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut high: Option<u8> = None;
    for &byte in data {
        if byte == b'>' {
            break;
        }
        if let Some(digit) = (byte as char).to_digit(16) {
            match high.take() {
                Some(h) => out.push(h << 4 | digit as u8),
                None => high = Some(digit as u8),
            }
        }
    }
    if let Some(h) = high {
        out.push(h << 4);
    }
    out
}

fn ascii85(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut group = [0u32; 5];
    let mut count = 0;
    let mut bytes = data
        .iter()
        .copied()
        .filter(|b| !super::object::is_space(*b))
        .peekable();
    if bytes.peek() == Some(&b'<') {
        // prefixo "<~" opcional
        let mut copy = bytes.clone();
        copy.next();
        if copy.peek() == Some(&b'~') {
            bytes.next();
            bytes.next();
        }
    }
    let flush = |group: &[u32; 5], count: usize, out: &mut Vec<u8>| {
        let mut padded = *group;
        for slot in padded.iter_mut().skip(count) {
            *slot = 84;
        }
        let value = padded.iter().fold(0u64, |acc, &d| acc * 85 + u64::from(d)) as u32;
        out.extend_from_slice(&value.to_be_bytes()[..count - 1]);
    };
    for byte in bytes {
        match byte {
            b'~' => break,
            b'z' if count == 0 => out.extend_from_slice(&[0; 4]),
            b'!'..=b'u' => {
                group[count] = u32::from(byte - b'!');
                count += 1;
                if count == 5 {
                    flush(&group, 5, &mut out);
                    count = 0;
                }
            }
            _ => {}
        }
    }
    if count > 1 {
        flush(&group, count, &mut out);
    }
    out
}

fn run_length(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(&length) = data.get(i) {
        i += 1;
        match length {
            128 => break,
            0..=127 => {
                let end = (i + usize::from(length) + 1).min(data.len());
                out.extend_from_slice(&data[i..end]);
                i = end;
            }
            _ => {
                if let Some(&byte) = data.get(i) {
                    out.extend(std::iter::repeat_n(byte, 257 - usize::from(length)));
                }
                i += 1;
            }
        }
    }
    out
}

fn lzw(data: &[u8], early: bool) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    // entradas de código 258 em diante
    let mut table: Vec<Vec<u8>> = Vec::new();
    let mut bits = 9u32;
    let (mut buffer, mut have) = (0u64, 0u32);
    let mut previous: Option<Vec<u8>> = None;
    for &byte in data {
        buffer = buffer << 8 | u64::from(byte);
        have += 8;
        while have >= bits {
            let code = ((buffer >> (have - bits)) & ((1 << bits) - 1)) as usize;
            have -= bits;
            buffer &= (1 << have) - 1;
            match code {
                256 => {
                    table.clear();
                    bits = 9;
                    previous = None;
                    continue;
                }
                257 => return out,
                _ => {}
            }
            let entry: Vec<u8> = if code < 256 {
                vec![code as u8]
            } else if code >= 258 && code - 258 < table.len() {
                table[code - 258].clone()
            } else if code == 258 + table.len() {
                match &previous {
                    Some(p) => {
                        let mut entry = p.clone();
                        entry.push(p[0]);
                        entry
                    }
                    None => return out,
                }
            } else {
                return out;
            };
            out.extend_from_slice(&entry);
            if let Some(mut p) = previous.take() {
                p.push(entry[0]);
                table.push(p);
            }
            previous = Some(entry);
            bits = match 258 + table.len() + usize::from(early) {
                0..=511 => 9,
                512..=1023 => 10,
                1024..=2047 => 11,
                _ => 12,
            };
        }
    }
    out
}

fn predictor(data: Vec<u8>, params: &Dict, resolve: &dyn Fn(&Obj) -> Obj) -> Vec<u8> {
    let get = |key: &str, default: i64| {
        params
            .get(key)
            .map(resolve)
            .and_then(|o| o.as_i64())
            .unwrap_or(default)
    };
    let predictor = get("Predictor", 1);
    if predictor < 2 {
        return data;
    }
    let colors = get("Colors", 1).clamp(1, 32) as usize;
    let bits = get("BitsPerComponent", 8).clamp(1, 16) as usize;
    let columns = get("Columns", 1).clamp(1, 1 << 20) as usize;
    let bytes_per_pixel = (colors * bits).div_ceil(8);
    let row_bytes = (colors * bits * columns).div_ceil(8);
    if predictor == 2 {
        // TIFF: só o caso de 8 bits
        if bits != 8 {
            return data;
        }
        let mut out = data;
        for row in out.chunks_mut(row_bytes) {
            for i in bytes_per_pixel..row.len() {
                row[i] = row[i].wrapping_add(row[i - bytes_per_pixel]);
            }
        }
        return out;
    }
    let mut out = Vec::with_capacity(data.len());
    let mut previous = vec![0u8; row_bytes];
    for chunk in data.chunks(row_bytes + 1) {
        let kind = chunk[0];
        let mut row = chunk[1..].to_vec();
        row.resize(row_bytes, 0);
        for i in 0..row_bytes {
            let left = if i >= bytes_per_pixel {
                row[i - bytes_per_pixel]
            } else {
                0
            };
            let up = previous[i];
            let up_left = if i >= bytes_per_pixel {
                previous[i - bytes_per_pixel]
            } else {
                0
            };
            row[i] = row[i].wrapping_add(match kind {
                1 => left,
                2 => up,
                3 => ((u16::from(left) + u16::from(up)) / 2) as u8,
                4 => paeth(left, up, up_left),
                _ => 0,
            });
        }
        out.extend_from_slice(&row);
        previous = row;
    }
    out
}

fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let (ia, ib, ic) = (i32::from(a), i32::from(b), i32::from(c));
    let p = ia + ib - ic;
    let (pa, pb, pc) = ((p - ia).abs(), (p - ib).abs(), (p - ic).abs());
    if pa <= pb && pa <= pc {
        a
    } else if pb <= pc {
        b
    } else {
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_filters() {
        assert_eq!(ascii_hex(b"48 65 6C6c 6F7>"), b"Hellop");
        assert_eq!(ascii85(b"<~87cURD]i,\"Ebo80~>"), b"Hello World!");
        assert_eq!(ascii85(b"z"), [0; 4]);
        assert_eq!(
            run_length(&[2, b'a', b'b', b'c', 254, b'x', 128]),
            b"abcxxx"
        );
    }

    #[test]
    fn png_up_predictor() {
        let mut params = Dict::new();
        params.insert("Predictor".into(), Obj::Int(12));
        params.insert("Columns".into(), Obj::Int(3));
        let data = vec![2, 1, 2, 3, 2, 1, 1, 1];
        assert_eq!(predictor(data, &params, &|o| o.clone()), [1, 2, 3, 2, 3, 4]);
    }

    #[test]
    fn lzw_spec_example() {
        // exemplo da ISO 32000-1 7.4.4.2: 45 45 45 45 45 65 45 45 45 66
        let encoded = [0x80, 0x0b, 0x60, 0x50, 0x22, 0x0c, 0x0c, 0x85, 0x01];
        assert_eq!(
            lzw(&encoded, true),
            [45, 45, 45, 45, 45, 65, 45, 45, 45, 66]
        );
    }

    #[test]
    fn unknown_filters_give_nothing() {
        let mut dict = Dict::new();
        dict.insert("Filter".into(), Obj::Name("DCTDecode".into()));
        assert!(decode(&dict, vec![1, 2, 3], &|o| o.clone()).is_empty());
    }
}
