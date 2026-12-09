//! Leitor de planilhas, só leitura de células: `XLSX` (ZIP + XML) e `XLS` (OLE2/CFB + BIFF8).
//!
//! Novo em relação ao Java (que usava Apache POI). Só `std`: a descompressão é [`crate::inflate`]; o XML do `XLSX` passa por um
//! tokenizador mínimo e privado deste módulo (`xml`), a ser trocado por `lang::xml` quando ele existir (DRC-33).
//!
//! ```
//! # use br_commons::sheet;
//! assert!(sheet::read(b"nao e planilha").is_err());
//! ```

mod cfb;
mod xls;
mod xlsx;
mod xml;
pub mod zip;

use crate::chrono::DateTime;
use std::fmt;

/// Uma célula; as fórmulas valem pelo último resultado calculado.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Cell {
    /// Sem valor.
    #[default]
    Empty,
    /// Texto.
    Text(String),
    /// Número.
    Number(f64),
    /// Lógico.
    Bool(bool),
    /// Número de formato de data/hora, já convertido.
    DateTime(DateTime),
    /// Erro da planilha, como `#DIV/0!`.
    Error(String),
}

impl Cell {
    /// Verdadeiro se a célula não tem valor (ou só tem texto vazio).
    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Empty) || matches!(self, Self::Text(text) if text.is_empty())
    }

    /// O valor como texto: números sem `.0` desnecessário, datas em ISO, lógicos `TRUE`/`FALSE`.
    pub fn text(&self) -> String {
        match self {
            Self::Empty => String::new(),
            Self::Text(text) | Self::Error(text) => text.clone(),
            Self::Number(number) => format_number(*number),
            Self::Bool(value) => if *value { "TRUE" } else { "FALSE" }.to_owned(),
            Self::DateTime(date_time) => date_time.to_string(),
        }
    }
}

/// `1.0` vira `1`; os demais saem na representação mais curta que volta ao mesmo número.
fn format_number(number: f64) -> String {
    if number.is_finite() && number.fract() == 0.0 && number.abs() < 1e15 {
        format!("{number:.0}")
    } else {
        number.to_string()
    }
}

/// Uma aba: o nome e as células, linha a linha, a partir de A1.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sheet {
    name: String,
    hidden: bool,
    rows: Vec<Vec<Cell>>,
}

impl Sheet {
    pub(crate) fn new(name: String, hidden: bool) -> Self {
        Self {
            name,
            hidden,
            rows: Vec::new(),
        }
    }

    /// O nome da aba.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Verdadeiro se a aba está oculta.
    pub fn is_hidden(&self) -> bool {
        self.hidden
    }

    /// As linhas, da primeira à última com valor; cada uma vai até a última coluna com valor dela.
    pub fn rows(&self) -> &[Vec<Cell>] {
        &self.rows
    }

    /// A célula da linha `row` e coluna `column` (de 0); [`Cell::Empty`] fora do que foi lido.
    pub fn cell(&self, row: usize, column: usize) -> &Cell {
        const EMPTY: Cell = Cell::Empty;
        self.rows
            .get(row)
            .and_then(|cells| cells.get(column))
            .unwrap_or(&EMPTY)
    }

    pub(crate) fn set(&mut self, row: usize, column: usize, cell: Cell) {
        if self.rows.len() <= row {
            self.rows.resize_with(row + 1, Vec::new);
        }
        let cells = &mut self.rows[row];
        if cells.len() <= column {
            cells.resize(column + 1, Cell::Empty);
        }
        cells[column] = cell;
    }
}

/// Um arquivo de planilha lido.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Workbook {
    sheets: Vec<Sheet>,
}

impl Workbook {
    /// As abas, na ordem do arquivo.
    pub fn sheets(&self) -> &[Sheet] {
        &self.sheets
    }

    /// A aba de nome `name`.
    pub fn sheet(&self, name: &str) -> Option<&Sheet> {
        self.sheets.iter().find(|sheet| sheet.name == name)
    }
}

/// Por que uma planilha não foi lida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SheetError {
    /// Não é `XLSX` nem `XLS`.
    Format,
    /// É de um dos formatos, mas está quebrada: a causa.
    Corrupt(String),
    /// Pede senha (criptografia), não suportado.
    Encrypted,
    /// Tem algo que este leitor não lê (ZIP64, BIFF antigo, …): o quê.
    Unsupported(String),
}

impl SheetError {
    pub(crate) fn corrupt(why: impl Into<String>) -> Self {
        Self::Corrupt(why.into())
    }
}

impl fmt::Display for SheetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Format => f.write_str("not an XLSX or XLS file"),
            Self::Corrupt(why) => write!(f, "corrupt spreadsheet: {why}"),
            Self::Encrypted => f.write_str("encrypted spreadsheet"),
            Self::Unsupported(what) => write!(f, "unsupported: {what}"),
        }
    }
}

impl std::error::Error for SheetError {}

/// Lê `bytes` como `XLSX` (começa por `PK`) ou `XLS` (começa pela assinatura OLE2).
pub fn read(bytes: &[u8]) -> Result<Workbook, SheetError> {
    if bytes.starts_with(b"PK") {
        xlsx::read(bytes)
    } else if bytes.starts_with(&cfb::SIGNATURE) {
        xls::read(bytes)
    } else {
        Err(SheetError::Format)
    }
}

/// Os `u16` little-endian de `bytes` (sobra descartada).
pub(crate) fn le16(bytes: &[u8]) -> impl Iterator<Item = u16> {
    bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|chunk| u16::from_le_bytes(*chunk))
}

/// Os `u32` little-endian de `bytes` (sobra descartada).
pub(crate) fn le32(bytes: &[u8]) -> impl Iterator<Item = u32> {
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|chunk| u32::from_le_bytes(*chunk))
}

/// Número de série de data/hora do Excel para [`DateTime`]; `date1904` escolhe a época do Mac antigo.
pub(crate) fn serial_to_date_time(serial: f64, date1904: bool) -> Option<DateTime> {
    if !serial.is_finite() || !(0.0..2_958_466.0).contains(&serial) {
        return None;
    }
    let mut days = serial.floor() as i64;
    let mut seconds = ((serial - serial.floor()) * 86_400.0).round() as i64;
    if seconds >= 86_400 {
        days += 1;
        seconds -= 86_400;
    }
    let epoch_days = if date1904 {
        days - 24_107
    } else if days < 60 {
        // o Excel conta um 29/02/1900 que não existiu
        days - 25_568
    } else {
        days - 25_569
    };
    Some(DateTime::from_epoch_seconds(
        epoch_days * 86_400 + seconds,
        0,
    ))
}

/// Verdadeiro se o formato numérico embutido `id` é de data/hora.
pub(crate) fn builtin_is_date(id: u32) -> bool {
    matches!(id, 14..=22 | 27..=36 | 45..=47 | 50..=58)
}

/// Verdadeiro se o código de formato `code` mostra data ou hora (e não só número).
pub(crate) fn code_is_date(code: &str) -> bool {
    let mut in_quote = false;
    let mut in_bracket = false;
    let mut skip = false;
    let mut date = false;
    for ch in code.chars() {
        if skip {
            skip = false;
        } else if in_quote {
            in_quote = ch != '"';
        } else if in_bracket {
            if ch == ']' {
                in_bracket = false;
            }
        } else {
            match ch {
                '"' => in_quote = true,
                '[' => in_bracket = true,
                '\\' | '_' | '*' => skip = true,
                'y' | 'Y' | 'd' | 'D' | 'h' | 'H' | 's' | 'S' | 'm' | 'M' => date = true,
                _ => {}
            }
        }
    }
    date && !code.eq_ignore_ascii_case("general")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chrono::Date;

    pub(crate) fn expected_book(workbook: &Workbook) {
        let sheets = workbook.sheets();
        assert_eq!(
            sheets.iter().map(Sheet::name).collect::<Vec<_>>(),
            ["Contas", "Segunda"]
        );
        let first = &sheets[0];
        let text = |row: usize, column: usize| first.cell(row, column).text();
        assert_eq!(text(0, 0), "Descrição");
        assert_eq!(first.cell(1, 0), &Cell::Text("Café & pão".into()));
        assert_eq!(first.cell(1, 1), &Cell::Number(-12.5));
        let day = Date::new(2026, 1, 2).and_then(|date| DateTime::new(date, 0, 0, 0, 0));
        assert_eq!(Some(first.cell(1, 2)), day.map(Cell::DateTime).as_ref());
        assert_eq!(first.cell(2, 0).text(), "Salário");
        assert_eq!(first.cell(2, 1), &Cell::Number(3000.0));
        assert_eq!(first.cell(2, 3), &Cell::Empty);
        assert_eq!(first.cell(3, 0), &Cell::Empty);
        assert_eq!(first.cell(5, 0).text(), "Total");
        assert_eq!(first.cell(5, 2).text(), "linha 1\nlinha 2");
        assert_eq!(first.cell(5, 3), &Cell::Number(0.1));
        assert_eq!(first.cell(9, 9), &Cell::Empty);
        assert_eq!(sheets[1].cell(0, 0).text(), "Café & pão");
        assert_eq!(sheets[1].cell(0, 1), &Cell::Number(1_234_567.891));
    }

    #[test]
    fn serials_become_dates() {
        let at = |serial, mac| serial_to_date_time(serial, mac).map(|dt| dt.to_string());
        assert_eq!(at(46024.0, false).as_deref(), Some("2026-01-02T00:00:00"));
        assert_eq!(at(25569.5, false).as_deref(), Some("1970-01-01T12:00:00"));
        assert_eq!(at(1.0, false).as_deref(), Some("1900-01-01T00:00:00"));
        assert_eq!(at(61.0, false).as_deref(), Some("1900-03-01T00:00:00"));
        assert_eq!(at(0.0, true).as_deref(), Some("1904-01-01T00:00:00"));
        assert_eq!(at(-1.0, false), None);
    }

    #[test]
    fn date_formats_are_told_from_number_formats() {
        for code in [
            "dd/mm/yyyy",
            "yyyy-mm-dd hh:mm:ss",
            "[$-416]d mmmm",
            "h:mm AM/PM",
        ] {
            assert!(code_is_date(code), "{code}");
        }
        for code in [
            "General",
            "0.00",
            "#,##0.00",
            "\"dias\" 0",
            "[Red]0.0;\\d0",
            "0.00E+00",
        ] {
            assert!(!code_is_date(code), "{code}");
        }
        assert!(builtin_is_date(14) && !builtin_is_date(2));
    }

    #[test]
    fn numbers_print_short() {
        assert_eq!(Cell::Number(3.0).text(), "3");
        assert_eq!(Cell::Number(0.1).text(), "0.1");
        assert_eq!(Cell::Bool(true).text(), "TRUE");
        assert!(Cell::Text(String::new()).is_empty());
    }

    #[test]
    fn what_is_neither_is_a_format_error() {
        assert_eq!(read(b"a,b\n1,2").unwrap_err(), SheetError::Format);
        assert_eq!(read(b"").unwrap_err(), SheetError::Format);
    }
}
