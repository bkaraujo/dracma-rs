//! Leitor de arquivos ZIP (somente leitura): diretório central, entradas `stored` e `deflate`.
//!
//! Sem ZIP64, sem criptografia, sem volumes. Cada entrada tem o CRC-32 conferido ao ser lida.

use crate::inflate::{self, MAX_OUTPUT};
use std::fmt;

/// Por que um ZIP ou uma entrada não foi lido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ZipError {
    /// Não é um ZIP (sem fim de diretório central).
    NotZip,
    /// Estrutura quebrada: a causa.
    Corrupt(&'static str),
    /// Recurso não suportado (criptografia, ZIP64, método de compressão).
    Unsupported(&'static str),
    /// Não há entrada com o nome pedido.
    Missing,
    /// A descompressão falhou.
    Inflate(inflate::InflateError),
    /// O CRC-32 do conteúdo não confere.
    Checksum,
}

impl fmt::Display for ZipError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotZip => f.write_str("not a zip file"),
            Self::Corrupt(why) => write!(f, "corrupt zip: {why}"),
            Self::Unsupported(what) => write!(f, "unsupported zip feature: {what}"),
            Self::Missing => f.write_str("zip entry not found"),
            Self::Inflate(error) => write!(f, "zip entry: {error}"),
            Self::Checksum => f.write_str("zip entry checksum mismatch"),
        }
    }
}

impl std::error::Error for ZipError {}

#[derive(Debug, Clone)]
struct Entry {
    name: String,
    method: u16,
    flags: u16,
    crc: u32,
    compressed: usize,
    size: usize,
    offset: usize,
}

/// Um ZIP aberto sobre os bytes dele.
#[derive(Debug)]
pub struct Archive<'a> {
    data: &'a [u8],
    entries: Vec<Entry>,
}

fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

impl<'a> Archive<'a> {
    /// Abre `data`, lendo o diretório central.
    pub fn open(data: &'a [u8]) -> Result<Self, ZipError> {
        const EOCD: u32 = 0x0605_4b50;
        const CENTRAL: u32 = 0x0201_4b50;
        let lowest = data.len().saturating_sub(22 + 65_535);
        let eocd = (lowest..=data.len().saturating_sub(22))
            .rev()
            .find(|&at| u32_at(data, at) == Some(EOCD))
            .ok_or(ZipError::NotZip)?;
        let count = u16_at(data, eocd + 10).ok_or(ZipError::Corrupt("end record"))?;
        let central_size = u32_at(data, eocd + 12).ok_or(ZipError::Corrupt("end record"))?;
        let central_at = u32_at(data, eocd + 16).ok_or(ZipError::Corrupt("end record"))?;
        if count == 0xffff || central_size == 0xffff_ffff || central_at == 0xffff_ffff {
            return Err(ZipError::Unsupported("zip64"));
        }
        let mut at = central_at as usize;
        let mut entries = Vec::with_capacity(usize::from(count));
        for _ in 0..count {
            if u32_at(data, at) != Some(CENTRAL) {
                return Err(ZipError::Corrupt("central directory"));
            }
            let field16 = |offset: usize| {
                u16_at(data, at + offset).ok_or(ZipError::Corrupt("central directory"))
            };
            let field32 = |offset: usize| {
                u32_at(data, at + offset).ok_or(ZipError::Corrupt("central directory"))
            };
            let (flags, method) = (field16(8)?, field16(10)?);
            let (crc, compressed, size) = (field32(16)?, field32(20)?, field32(24)?);
            let (name_len, extra_len, comment_len) = (
                usize::from(field16(28)?),
                usize::from(field16(30)?),
                usize::from(field16(32)?),
            );
            let offset = field32(42)?;
            let name = data
                .get(at + 46..at + 46 + name_len)
                .ok_or(ZipError::Corrupt("entry name"))?;
            entries.push(Entry {
                name: String::from_utf8_lossy(name).into_owned(),
                method,
                flags,
                crc,
                compressed: compressed as usize,
                size: size as usize,
                offset: offset as usize,
            });
            at += 46 + name_len + extra_len + comment_len;
        }
        Ok(Self { data, entries })
    }

    /// Os nomes das entradas, na ordem do diretório.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|entry| entry.name.as_str())
    }

    /// Verdadeiro se há uma entrada de nome `name`.
    pub fn contains(&self, name: &str) -> bool {
        self.entries.iter().any(|entry| entry.name == name)
    }

    /// O conteúdo da entrada `name`, descomprimido e com o CRC-32 conferido.
    pub fn read(&self, name: &str) -> Result<Vec<u8>, ZipError> {
        const LOCAL: u32 = 0x0403_4b50;
        let entry = self
            .entries
            .iter()
            .find(|entry| entry.name == name)
            .ok_or(ZipError::Missing)?;
        if entry.flags & 1 != 0 {
            return Err(ZipError::Unsupported("encryption"));
        }
        if entry.size > MAX_OUTPUT {
            return Err(ZipError::Inflate(inflate::InflateError::TooLarge));
        }
        let at = entry.offset;
        if u32_at(self.data, at) != Some(LOCAL) {
            return Err(ZipError::Corrupt("local header"));
        }
        let name_len =
            usize::from(u16_at(self.data, at + 26).ok_or(ZipError::Corrupt("local header"))?);
        let extra_len =
            usize::from(u16_at(self.data, at + 28).ok_or(ZipError::Corrupt("local header"))?);
        let start = at + 30 + name_len + extra_len;
        let raw = self
            .data
            .get(start..start + entry.compressed)
            .ok_or(ZipError::Corrupt("entry data"))?;
        let content = match entry.method {
            0 => raw.to_vec(),
            8 => inflate::inflate(raw).map_err(ZipError::Inflate)?,
            _ => return Err(ZipError::Unsupported("compression method")),
        };
        if content.len() != entry.size || inflate::crc32(&content) != entry.crc {
            return Err(ZipError::Checksum);
        }
        Ok(content)
    }
}

#[cfg(test)]
/// ZIP só com entradas `stored`, escrito à mão (para os testes).
pub(crate) fn stored_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, content) in entries {
        let offset = out.len() as u32;
        let crc = inflate::crc32(content);
        let mut local = Vec::new();
        local.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        local.extend_from_slice(&[20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        local.extend_from_slice(&crc.to_le_bytes());
        local.extend_from_slice(&(content.len() as u32).to_le_bytes());
        local.extend_from_slice(&(content.len() as u32).to_le_bytes());
        local.extend_from_slice(&(name.len() as u16).to_le_bytes());
        local.extend_from_slice(&[0, 0]);
        local.extend_from_slice(name.as_bytes());
        local.extend_from_slice(content);
        out.extend_from_slice(&local);
        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&[20, 0, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&(content.len() as u32).to_le_bytes());
        central.extend_from_slice(&(content.len() as u32).to_le_bytes());
        central.extend_from_slice(&(name.len() as u16).to_le_bytes());
        central.extend_from_slice(&[0; 12]);
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let central_at = out.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(central.len() as u32).to_le_bytes());
    out.extend_from_slice(&central_at.to_le_bytes());
    out.extend_from_slice(&[0, 0]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_stored_entries_and_checks_crc() {
        let zip = stored_zip(&[("a.txt", b"alfa"), ("dir/b.txt", b"beta")]);
        let archive = Archive::open(&zip).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(archive.names().collect::<Vec<_>>(), ["a.txt", "dir/b.txt"]);
        assert_eq!(archive.read("dir/b.txt"), Ok(b"beta".to_vec()));
        assert_eq!(archive.read("c"), Err(ZipError::Missing));
        let mut bad = zip.clone();
        bad[30 + 5] ^= 1;
        let archive = Archive::open(&bad).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(archive.read("a.txt"), Err(ZipError::Checksum));
    }

    #[test]
    fn rejects_what_is_no_zip() {
        assert_eq!(Archive::open(b"PK nothing").unwrap_err(), ZipError::NotZip);
        assert_eq!(Archive::open(b"").unwrap_err(), ZipError::NotZip);
    }

    #[test]
    fn reads_a_deflated_entry() {
        // python zipfile, ZIP_DEFLATED, "x.txt" = b"hello hello hello hello\n"
        let zip = include_bytes!("fixtures/deflated.zip");
        let archive = Archive::open(zip).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(
            archive.read("x.txt"),
            Ok(b"hello hello hello hello\n".to_vec())
        );
    }
}
