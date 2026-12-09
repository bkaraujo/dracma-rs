//! `XLS` (BIFF8 dentro de um CFB): fluxo `Workbook` com globais (abas, formatos, textos) e uma subsequência por aba.

use super::cfb::Cfb;
use super::le16;
use super::{
    Cell, Sheet, SheetError, Workbook, builtin_is_date, code_is_date, serial_to_date_time,
};
use std::collections::HashMap;

const BOF: u16 = 0x0809;
const EOF: u16 = 0x000a;
const CONTINUE: u16 = 0x003c;
const FILEPASS: u16 = 0x002f;
const DATEMODE: u16 = 0x0022;
const BOUNDSHEET: u16 = 0x0085;
const FORMAT: u16 = 0x041e;
const XF: u16 = 0x00e0;
const SST: u16 = 0x00fc;
const LABELSST: u16 = 0x00fd;
const LABEL: u16 = 0x0204;
const RSTRING: u16 = 0x00d6;
const NUMBER: u16 = 0x0203;
const RK: u16 = 0x027e;
const MULRK: u16 = 0x00bd;
const BOOLERR: u16 = 0x0205;
const FORMULA: u16 = 0x0006;
const STRING: u16 = 0x0207;

const MAX_ROWS: usize = 65_536;
const MAX_COLUMNS: usize = 256;

struct Record<'a> {
    id: u16,
    data: &'a [u8],
}

/// Os registros de `stream` a partir de `from`.
struct Records<'a> {
    stream: &'a [u8],
    pos: usize,
}

impl<'a> Iterator for Records<'a> {
    type Item = Record<'a>;

    fn next(&mut self) -> Option<Record<'a>> {
        let header = self.stream.get(self.pos..self.pos + 4)?;
        let id = u16::from_le_bytes([header[0], header[1]]);
        let len = usize::from(u16::from_le_bytes([header[2], header[3]]));
        let data = self.stream.get(self.pos + 4..self.pos + 4 + len)?;
        self.pos += 4 + len;
        Some(Record { id, data })
    }
}

fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

fn f64_at(data: &[u8], at: usize) -> Option<f64> {
    Some(f64::from_le_bytes(data.get(at..at + 8)?.try_into().ok()?))
}

pub(super) fn read(bytes: &[u8]) -> Result<Workbook, SheetError> {
    let cfb = Cfb::open(bytes).map_err(SheetError::corrupt)?;
    if cfb.has_stream("EncryptedPackage") {
        return Err(SheetError::Encrypted);
    }
    let stream = match cfb.stream("Workbook").or_else(|| cfb.stream("Book")) {
        Some(stream) => stream.map_err(SheetError::corrupt)?,
        None => return Err(SheetError::Format),
    };
    let mut globals = Globals::default();
    let mut records = Records {
        stream: &stream,
        pos: 0,
    };
    let first = records
        .next()
        .ok_or_else(|| SheetError::corrupt("empty workbook stream"))?;
    if first.id != BOF {
        return Err(SheetError::corrupt(
            "workbook stream does not start with BOF",
        ));
    }
    match u16_at(first.data, 0) {
        Some(0x0600) => {}
        Some(version) => {
            return Err(SheetError::Unsupported(format!(
                "BIFF version {version:#06x} (only BIFF8)"
            )));
        }
        None => return Err(SheetError::corrupt("short BOF")),
    }
    let mut depth = 1;
    while let Some(record) = records.next() {
        match record.id {
            BOF => depth += 1,
            EOF => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            FILEPASS => return Err(SheetError::Encrypted),
            DATEMODE => globals.date1904 = u16_at(record.data, 0) == Some(1),
            BOUNDSHEET => globals.add_sheet(record.data)?,
            FORMAT => {
                if let (Some(id), Some(code)) =
                    (u16_at(record.data, 0), unicode_string(record.data, 2))
                {
                    globals.formats.insert(u32::from(id), code);
                }
            }
            XF => {
                if let Some(format) = u16_at(record.data, 2) {
                    globals.xf_formats.push(u32::from(format));
                }
            }
            SST => {
                let mut chunks = vec![record.data];
                while let Some(next) = stream.get(records.pos..).and_then(|rest| {
                    Records {
                        stream: rest,
                        pos: 0,
                    }
                    .next()
                }) {
                    if next.id != CONTINUE {
                        break;
                    }
                    chunks.push(next.data);
                    records.pos += 4 + next.data.len();
                }
                globals.strings = shared_strings(&chunks);
            }
            _ => {}
        }
    }
    let date_xf: Vec<bool> = globals
        .xf_formats
        .iter()
        .map(|id| {
            globals
                .formats
                .get(id)
                .map_or_else(|| builtin_is_date(*id), |code| code_is_date(code))
        })
        .collect();
    let mut sheets = Vec::new();
    for (name, hidden, offset, is_sheet) in &globals.sheets {
        let mut sheet = Sheet::new(name.clone(), *hidden);
        if *is_sheet {
            read_sheet(&stream, *offset, &globals, &date_xf, &mut sheet)?;
            sheets.push(sheet);
        }
    }
    Ok(Workbook { sheets })
}

#[derive(Default)]
struct Globals {
    date1904: bool,
    /// nome, oculta, posição no fluxo, é planilha (e não gráfico/macro)
    sheets: Vec<(String, bool, usize, bool)>,
    formats: HashMap<u32, String>,
    xf_formats: Vec<u32>,
    strings: Vec<String>,
}

impl Globals {
    fn add_sheet(&mut self, data: &[u8]) -> Result<(), SheetError> {
        let bad = || SheetError::corrupt("BOUNDSHEET");
        let offset = u32_at(data, 0).ok_or_else(bad)? as usize;
        let state = *data.get(4).ok_or_else(bad)?;
        let kind = *data.get(5).ok_or_else(bad)?;
        let cch = usize::from(*data.get(6).ok_or_else(bad)?);
        let wide = data.get(7).ok_or_else(bad)? & 1 != 0;
        let raw = data.get(8..).ok_or_else(bad)?;
        let name = if wide {
            let units: Vec<u16> = le16(raw).take(cch).collect();
            String::from_utf16_lossy(&units)
        } else {
            raw.iter().take(cch).map(|&b| char::from(b)).collect()
        };
        self.sheets.push((name, state != 0, offset, kind == 0));
        Ok(())
    }
}

/// Texto `XLUnicodeString` (cch de 2 bytes, flags, caracteres) em `data[at..]`.
fn unicode_string(data: &[u8], at: usize) -> Option<String> {
    let cch = usize::from(u16_at(data, at)?);
    let flags = *data.get(at + 2)?;
    let mut pos = at + 3;
    if flags & 8 != 0 {
        pos += 2;
    }
    if flags & 4 != 0 {
        pos += 4;
    }
    if flags & 1 != 0 {
        let units: Vec<u16> = le16(data.get(pos..pos + cch * 2)?).collect();
        Some(String::from_utf16_lossy(&units))
    } else {
        Some(
            data.get(pos..pos + cch)?
                .iter()
                .map(|&b| char::from(b))
                .collect(),
        )
    }
}

/// Leitor sobre o SST e seus `CONTINUE`: os caracteres de um texto podem atravessar a emenda, e cada emenda traz um novo byte de flags.
struct Chunks<'a> {
    chunks: &'a [&'a [u8]],
    index: usize,
    pos: usize,
}

impl Chunks<'_> {
    fn left(&self) -> usize {
        self.chunks
            .get(self.index)
            .map_or(0, |chunk| chunk.len() - self.pos)
    }

    fn byte(&mut self) -> Option<u8> {
        while self.left() == 0 {
            self.index += 1;
            self.pos = 0;
            if self.index >= self.chunks.len() {
                return None;
            }
        }
        let value = self.chunks[self.index][self.pos];
        self.pos += 1;
        Some(value)
    }

    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes([self.byte()?, self.byte()?]))
    }

    fn u32(&mut self) -> Option<u32> {
        Some(u32::from(self.u16()?) | u32::from(self.u16()?) << 16)
    }

    fn skip(&mut self, count: usize) -> Option<()> {
        (0..count).try_for_each(|_| self.byte().map(drop))
    }

    fn string(&mut self) -> Option<String> {
        let cch = usize::from(self.u16()?);
        let flags = self.byte()?;
        let runs = if flags & 8 != 0 {
            usize::from(self.u16()?)
        } else {
            0
        };
        let ext = if flags & 4 != 0 {
            self.u32()? as usize
        } else {
            0
        };
        let mut wide = flags & 1 != 0;
        let mut units: Vec<u16> = Vec::new();
        let mut remaining = cch;
        while remaining > 0 {
            if self.left() == 0 {
                // emenda: novo byte de flags
                self.index += 1;
                self.pos = 0;
                if self.index >= self.chunks.len() {
                    return None;
                }
                wide = self.byte()? & 1 != 0;
            }
            let size = if wide { 2 } else { 1 };
            let take = remaining.min(self.left() / size);
            if take == 0 {
                // um caractere largo partido ao meio: não ocorre em arquivos válidos
                return None;
            }
            for _ in 0..take {
                if wide {
                    units.push(self.u16()?);
                } else {
                    units.push(u16::from(self.byte()?));
                }
            }
            remaining -= take;
        }
        let text = String::from_utf16_lossy(&units);
        self.skip(runs * 4)?;
        self.skip(ext)?;
        Some(text)
    }
}

fn shared_strings(chunks: &[&[u8]]) -> Vec<String> {
    let mut reader = Chunks {
        chunks,
        index: 0,
        pos: 0,
    };
    let (Some(_total), Some(unique)) = (reader.u32(), reader.u32()) else {
        return Vec::new();
    };
    let mut strings = Vec::new();
    for _ in 0..unique {
        match reader.string() {
            Some(text) => strings.push(text),
            None => break,
        }
    }
    strings
}

/// O valor de um campo RK (número de 30 bits).
fn rk(value: u32) -> f64 {
    let number = if value & 2 != 0 {
        f64::from((value as i32) >> 2)
    } else {
        f64::from_bits(u64::from(value & 0xffff_fffc) << 32)
    };
    if value & 1 != 0 {
        number / 100.0
    } else {
        number
    }
}

fn read_sheet(
    stream: &[u8],
    offset: usize,
    globals: &Globals,
    date_xf: &[bool],
    sheet: &mut Sheet,
) -> Result<(), SheetError> {
    let start = stream
        .get(offset..)
        .ok_or_else(|| SheetError::corrupt("sheet offset out of range"))?;
    let mut records = Records {
        stream: start,
        pos: 0,
    };
    match records.next() {
        Some(Record { id: BOF, .. }) => {}
        _ => return Err(SheetError::corrupt("sheet does not start with BOF")),
    }
    let number = |value: f64, xf: u16| -> Cell {
        if date_xf.get(usize::from(xf)).copied().unwrap_or(false) {
            serial_to_date_time(value, globals.date1904).map_or(Cell::Number(value), Cell::DateTime)
        } else {
            Cell::Number(value)
        }
    };
    let mut depth = 1;
    // fórmula de texto à espera do registro STRING
    let mut pending_string: Option<(usize, usize)> = None;
    for record in records {
        let data = record.data;
        let pos = |at: usize| -> Option<(usize, usize)> {
            let (row, column) = (
                usize::from(u16_at(data, at)?),
                usize::from(u16_at(data, at + 2)?),
            );
            (row < MAX_ROWS && column < MAX_COLUMNS).then_some((row, column))
        };
        match record.id {
            BOF => depth += 1,
            EOF => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ if depth > 1 => {}
            LABELSST => {
                if let (Some((row, column)), Some(index)) = (pos(0), u32_at(data, 6))
                    && let Some(text) = globals.strings.get(index as usize)
                {
                    sheet.set(row, column, Cell::Text(text.clone()));
                }
            }
            LABEL | RSTRING => {
                if let (Some((row, column)), Some(text)) = (pos(0), unicode_string(data, 6)) {
                    sheet.set(row, column, Cell::Text(text));
                }
            }
            NUMBER => {
                if let (Some((row, column)), Some(xf), Some(value)) =
                    (pos(0), u16_at(data, 4), f64_at(data, 6))
                {
                    sheet.set(row, column, number(value, xf));
                }
            }
            RK => {
                if let (Some((row, column)), Some(xf), Some(value)) =
                    (pos(0), u16_at(data, 4), u32_at(data, 6))
                {
                    sheet.set(row, column, number(rk(value), xf));
                }
            }
            MULRK => {
                if let Some((row, first)) = pos(0) {
                    let count = data.len().saturating_sub(6) / 6;
                    for i in 0..count {
                        let at = 4 + i * 6;
                        if let (Some(xf), Some(value)) = (u16_at(data, at), u32_at(data, at + 2))
                            && first + i < MAX_COLUMNS
                        {
                            sheet.set(row, first + i, number(rk(value), xf));
                        }
                    }
                }
            }
            BOOLERR => {
                if let (Some((row, column)), Some(&value), Some(&is_error)) =
                    (pos(0), data.get(6), data.get(7))
                {
                    sheet.set(
                        row,
                        column,
                        if is_error == 0 {
                            Cell::Bool(value != 0)
                        } else {
                            Cell::Error(error_name(value))
                        },
                    );
                }
            }
            FORMULA => {
                if let (Some((row, column)), Some(xf), Some(result)) =
                    (pos(0), u16_at(data, 4), data.get(6..14))
                {
                    if result[6] == 0xff && result[7] == 0xff {
                        match result[0] {
                            0 => pending_string = Some((row, column)),
                            1 => sheet.set(row, column, Cell::Bool(result[2] != 0)),
                            2 => sheet.set(row, column, Cell::Error(error_name(result[2]))),
                            _ => {}
                        }
                    } else if let Some(value) = f64_at(data, 6) {
                        sheet.set(row, column, number(value, xf));
                    }
                }
            }
            STRING => {
                if let Some((row, column)) = pending_string.take()
                    && let Some(text) = unicode_string(data, 0)
                {
                    sheet.set(row, column, Cell::Text(text));
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn error_name(code: u8) -> String {
    match code {
        0x00 => "#NULL!",
        0x07 => "#DIV/0!",
        0x0f => "#VALUE!",
        0x17 => "#REF!",
        0x1d => "#NAME?",
        0x24 => "#NUM!",
        0x2a => "#N/A",
        _ => "#ERR!",
    }
    .to_owned()
}

#[cfg(test)]
mod tests {
    use super::super::tests::expected_book;
    use super::super::{SheetError, read};
    use super::*;

    #[test]
    fn libreoffice_xls() {
        let workbook =
            read(include_bytes!("fixtures/book.xls")).unwrap_or_else(|error| panic!("{error}"));
        expected_book(&workbook);
    }

    #[test]
    fn rk_numbers() {
        assert_eq!(rk(2 | (5 << 2)), 5.0);
        assert_eq!(rk(3 | (1234 << 2)), 12.34);
        assert_eq!(rk((-3i32 << 2) as u32 | 2), -3.0);
        // 1.5 como double: 0x3FF8_0000_0000_0000 -> palavra alta
        assert_eq!(rk(0x3ff8_0000), 1.5);
    }

    #[test]
    fn strings_cross_continue_with_new_flags() {
        // "abcd" comprimido, depois "éé" largo ("é" = U+00E9) partido entre dois blocos
        let first: Vec<u8> = [
            &2u32.to_le_bytes()[..],
            &2u32.to_le_bytes(),
            &[4, 0, 0],
            b"abcd",
            &[3, 0, 1, 0xe9, 0],
        ]
        .concat();
        let second: Vec<u8> = vec![1, 0xe9, 0, 0x2d, 0];
        let strings = shared_strings(&[&first, &second]);
        assert_eq!(strings, ["abcd", "éé-"]);
    }

    #[test]
    fn what_is_cfb_without_workbook_is_a_format_error() {
        let file = super::super::cfb::tests::build(&[1, 2, 3], &[0u8; 4096]);
        assert_eq!(read(&file).unwrap_err(), SheetError::Format);
    }

    #[test]
    fn cut_files_are_corrupt() {
        let mut cut = include_bytes!("fixtures/book.xls").to_vec();
        cut.truncate(3000);
        assert!(matches!(read(&cut), Err(SheetError::Corrupt(_))));
    }
}
