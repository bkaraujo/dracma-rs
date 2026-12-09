//! Descompressão DEFLATE (RFC 1951) e zlib (RFC 1950), só `std`.
//!
//! Base de `ZIP` (`sheet`) e de `FlateDecode` (`pdf`). Só descomprime; não há compressão.

use std::fmt;

/// Teto do que uma descompressão produz, contra "bombas" de compressão.
pub const MAX_OUTPUT: usize = 512 * 1024 * 1024;

/// Por que um fluxo não foi descomprimido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InflateError {
    /// O fluxo termina antes do fim.
    Truncated,
    /// Bloco, código ou distância inválidos.
    Corrupt,
    /// Cabeçalho zlib inválido (ou dicionário pré-definido, não suportado).
    Header,
    /// Soma de verificação (Adler-32) não confere.
    Checksum,
    /// A saída passaria de [`MAX_OUTPUT`].
    TooLarge,
}

impl fmt::Display for InflateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Truncated => "deflate stream truncated",
            Self::Corrupt => "deflate stream corrupt",
            Self::Header => "invalid zlib header",
            Self::Checksum => "zlib checksum mismatch",
            Self::TooLarge => "inflated data too large",
        })
    }
}

impl std::error::Error for InflateError {}

/// Descomprime um fluxo DEFLATE cru.
pub fn inflate(data: &[u8]) -> Result<Vec<u8>, InflateError> {
    let (out, result) = inflate_partial(data);
    result.map(|()| out)
}

/// Descomprime um fluxo DEFLATE cru; em erro devolve também o que já tinha saído.
pub fn inflate_partial(data: &[u8]) -> (Vec<u8>, Result<(), InflateError>) {
    let mut out = Vec::with_capacity(data.len().saturating_mul(3).min(1 << 24));
    let result = Inflater::new(data).run(&mut out);
    (out, result)
}

/// Descomprime um fluxo zlib (cabeçalho de 2 bytes, DEFLATE, Adler-32).
pub fn zlib(data: &[u8]) -> Result<Vec<u8>, InflateError> {
    let (out, result) = zlib_partial(data, true);
    result.map(|()| out)
}

/// Como [`zlib`], mas devolve o que saiu mesmo em erro; `verify` liga a conferência do Adler-32 (PDFs reais costumam errar nele).
pub fn zlib_partial(data: &[u8], verify: bool) -> (Vec<u8>, Result<(), InflateError>) {
    if data.len() < 2 {
        return (Vec::new(), Err(InflateError::Truncated));
    }
    let (cmf, flg) = (data[0], data[1]);
    if cmf & 0x0f != 8 || (u16::from(cmf) << 8 | u16::from(flg)) % 31 != 0 || flg & 0x20 != 0 {
        return (Vec::new(), Err(InflateError::Header));
    }
    let mut out = Vec::with_capacity(data.len().saturating_mul(3).min(1 << 24));
    let mut inflater = Inflater::new(&data[2..]);
    let result = inflater.run(&mut out);
    if result.is_ok() && verify {
        let tail = inflater.rest();
        if tail.len() >= 4 {
            let expected = u32::from_be_bytes([tail[0], tail[1], tail[2], tail[3]]);
            if adler32(&out) != expected {
                return (out, Err(InflateError::Checksum));
            }
        } else {
            return (out, Err(InflateError::Truncated));
        }
    }
    (out, result)
}

/// Adler-32 de `data`.
pub fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for chunk in data.chunks(5552) {
        for &byte in chunk {
            a += u32::from(byte);
            b += a;
        }
        a %= 65521;
        b %= 65521;
    }
    b << 16 | a
}

/// CRC-32 (IEEE) de `data`, o do ZIP.
pub fn crc32(data: &[u8]) -> u32 {
    static TABLE: std::sync::LazyLock<[u32; 256]> = std::sync::LazyLock::new(|| {
        let mut table = [0u32; 256];
        for (i, slot) in table.iter_mut().enumerate() {
            let mut c = i as u32;
            for _ in 0..8 {
                c = if c & 1 != 0 {
                    0xedb8_8320 ^ (c >> 1)
                } else {
                    c >> 1
                };
            }
            *slot = c;
        }
        table
    });
    let mut crc = !0u32;
    for &byte in data {
        crc = TABLE[((crc ^ u32::from(byte)) & 0xff) as usize] ^ (crc >> 8);
    }
    !crc
}

const MAX_BITS: usize = 15;

/// Tabela de Huffman canônica: contagem por comprimento e símbolos ordenados.
struct Huffman {
    count: [u16; MAX_BITS + 1],
    symbol: Vec<u16>,
}

impl Huffman {
    fn new(lengths: &[u8]) -> Result<Self, InflateError> {
        let mut count = [0u16; MAX_BITS + 1];
        for &length in lengths {
            count[usize::from(length)] += 1;
        }
        let mut left = 1i32;
        for &c in &count[1..] {
            left = (left << 1) - i32::from(c);
            if left < 0 {
                return Err(InflateError::Corrupt);
            }
        }
        let mut offsets = [0u16; MAX_BITS + 2];
        for bits in 1..=MAX_BITS {
            offsets[bits + 1] = offsets[bits] + count[bits];
        }
        let mut symbol = vec![0u16; lengths.len()];
        for (sym, &length) in lengths.iter().enumerate() {
            if length != 0 {
                symbol[usize::from(offsets[usize::from(length)])] = sym as u16;
                offsets[usize::from(length)] += 1;
            }
        }
        Ok(Self { count, symbol })
    }
}

struct Inflater<'a> {
    data: &'a [u8],
    pos: usize,
    bit_buf: u32,
    bit_count: u32,
}

const LENGTH_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LENGTH_EXTRA: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];
const CODE_LENGTH_ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

impl<'a> Inflater<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            pos: 0,
            bit_buf: 0,
            bit_count: 0,
        }
    }

    /// Bytes ainda não consumidos (após o último bloco; os bits que sobram do byte já foram descartados).
    fn rest(&self) -> &'a [u8] {
        &self.data[self.pos..]
    }

    fn bits(&mut self, need: u32) -> Result<u32, InflateError> {
        while self.bit_count < need {
            let byte = *self.data.get(self.pos).ok_or(InflateError::Truncated)?;
            self.pos += 1;
            self.bit_buf |= u32::from(byte) << self.bit_count;
            self.bit_count += 8;
        }
        let value = self.bit_buf & ((1u32 << need) - 1);
        self.bit_buf >>= need;
        self.bit_count -= need;
        Ok(value)
    }

    fn decode(&mut self, table: &Huffman) -> Result<u16, InflateError> {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for length in 1..=MAX_BITS {
            code |= self.bits(1)? as i32;
            let count = i32::from(table.count[length]);
            if code - count < first {
                return Ok(table.symbol[(index + (code - first)) as usize]);
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        Err(InflateError::Corrupt)
    }

    fn run(&mut self, out: &mut Vec<u8>) -> Result<(), InflateError> {
        loop {
            let last = self.bits(1)?;
            match self.bits(2)? {
                0 => self.stored(out)?,
                1 => {
                    let mut lengths = [8u8; 288];
                    lengths[144..256].fill(9);
                    lengths[256..280].fill(7);
                    let lit = Huffman::new(&lengths)?;
                    let dist = Huffman::new(&[5u8; 30])?;
                    self.codes(out, &lit, &dist)?;
                }
                2 => {
                    let (lit, dist) = self.dynamic_tables()?;
                    self.codes(out, &lit, &dist)?;
                }
                _ => return Err(InflateError::Corrupt),
            }
            if last == 1 {
                self.bit_buf = 0;
                self.bit_count = 0;
                return Ok(());
            }
        }
    }

    fn stored(&mut self, out: &mut Vec<u8>) -> Result<(), InflateError> {
        // sobram menos de 8 bits no buffer: descartar o resto do byte atual os zera
        self.bit_buf = 0;
        self.bit_count = 0;
        let header = self
            .data
            .get(self.pos..self.pos + 4)
            .ok_or(InflateError::Truncated)?;
        let len = usize::from(u16::from_le_bytes([header[0], header[1]]));
        let nlen = u16::from_le_bytes([header[2], header[3]]);
        if len as u16 != !nlen {
            return Err(InflateError::Corrupt);
        }
        self.pos += 4;
        if out.len() + len > MAX_OUTPUT {
            return Err(InflateError::TooLarge);
        }
        let end = self.pos + len;
        let slice = self.data.get(self.pos..end).ok_or(InflateError::Truncated);
        match slice {
            Ok(slice) => {
                out.extend_from_slice(slice);
                self.pos = end;
                Ok(())
            }
            Err(error) => {
                out.extend_from_slice(&self.data[self.pos..]);
                self.pos = self.data.len();
                Err(error)
            }
        }
    }

    fn dynamic_tables(&mut self) -> Result<(Huffman, Huffman), InflateError> {
        let nlen = self.bits(5)? as usize + 257;
        let ndist = self.bits(5)? as usize + 1;
        let ncode = self.bits(4)? as usize + 4;
        if nlen > 286 || ndist > 30 {
            return Err(InflateError::Corrupt);
        }
        let mut lengths = [0u8; 19];
        for &slot in CODE_LENGTH_ORDER.iter().take(ncode) {
            lengths[slot] = self.bits(3)? as u8;
        }
        let code_table = Huffman::new(&lengths)?;
        let mut all = vec![0u8; nlen + ndist];
        let mut i = 0;
        while i < nlen + ndist {
            let symbol = self.decode(&code_table)?;
            if symbol < 16 {
                all[i] = symbol as u8;
                i += 1;
            } else {
                let (value, repeat) = match symbol {
                    16 => {
                        if i == 0 {
                            return Err(InflateError::Corrupt);
                        }
                        (all[i - 1], 3 + self.bits(2)? as usize)
                    }
                    17 => (0, 3 + self.bits(3)? as usize),
                    _ => (0, 11 + self.bits(7)? as usize),
                };
                if i + repeat > nlen + ndist {
                    return Err(InflateError::Corrupt);
                }
                all[i..i + repeat].fill(value);
                i += repeat;
            }
        }
        if all[256] == 0 {
            return Err(InflateError::Corrupt);
        }
        Ok((Huffman::new(&all[..nlen])?, Huffman::new(&all[nlen..])?))
    }

    fn codes(
        &mut self,
        out: &mut Vec<u8>,
        lit: &Huffman,
        dist: &Huffman,
    ) -> Result<(), InflateError> {
        loop {
            let symbol = usize::from(self.decode(lit)?);
            match symbol {
                0..=255 => out.push(symbol as u8),
                256 => return Ok(()),
                257..=285 => {
                    let index = symbol - 257;
                    let len = usize::from(LENGTH_BASE[index])
                        + self.bits(u32::from(LENGTH_EXTRA[index]))? as usize;
                    let d = usize::from(self.decode(dist)?);
                    if d >= 30 {
                        return Err(InflateError::Corrupt);
                    }
                    let distance =
                        usize::from(DIST_BASE[d]) + self.bits(u32::from(DIST_EXTRA[d]))? as usize;
                    if distance > out.len() {
                        return Err(InflateError::Corrupt);
                    }
                    if out.len() + len > MAX_OUTPUT {
                        return Err(InflateError::TooLarge);
                    }
                    let start = out.len() - distance;
                    for k in 0..len {
                        let byte = out[start + k];
                        out.push(byte);
                    }
                }
                _ => return Err(InflateError::Corrupt),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // python: zlib.compress(b"hello hello hello hello\n", 9)
    const HELLO_ZLIB: [u8; 17] = [
        0x78, 0xda, 0xcb, 0x48, 0xcd, 0xc9, 0xc9, 0x57, 0xc8, 0x40, 0x27, 0xb9, 0x00, 0x70, 0xbe,
        0x08, 0xbb,
    ];

    #[test]
    fn stored_block() {
        let raw = [1, 3, 0, 0xfc, 0xff, b'a', b'b', b'c'];
        assert_eq!(inflate(&raw).unwrap_or_default(), b"abc");
    }

    #[test]
    fn fixed_huffman() {
        let raw = [0xcb, 0x48, 0xcd, 0xc9, 0xc9, 0x07, 0x00];
        assert_eq!(inflate(&raw).unwrap_or_default(), b"hello");
    }

    #[test]
    fn zlib_with_backreferences() {
        let out = zlib(&HELLO_ZLIB);
        assert_eq!(
            out.as_deref().map(String::from_utf8_lossy).as_deref(),
            Ok("hello hello hello hello\n")
        );
    }

    #[test]
    fn zlib_checksum_is_checked_and_can_be_skipped() {
        let mut bad = HELLO_ZLIB;
        bad[16] ^= 1;
        assert_eq!(zlib(&bad), Err(InflateError::Checksum));
        assert_eq!(zlib_partial(&bad, false).1, Ok(()));
    }

    #[test]
    fn truncated_and_corrupt() {
        assert_eq!(inflate(&[0xcb, 0x48]), Err(InflateError::Truncated));
        assert_eq!(inflate(&[0x07]), Err(InflateError::Corrupt));
        assert_eq!(zlib(&[0x00, 0x00]), Err(InflateError::Header));
        let (partial, result) = inflate_partial(&[0xcb, 0x48, 0xcd, 0xc9]);
        assert!(result.is_err());
        assert!(partial.starts_with(b"he"));
    }

    #[test]
    fn checksums() {
        assert_eq!(adler32(b"Wikipedia"), 0x11e6_0398);
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }
}
