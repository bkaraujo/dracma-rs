//! Leitor de PDF, só `std`: o texto de cada página, em linhas de células com a posição de cada uma.
//!
//! Novo em relação ao Java (que usava Apache PDFBox). Lê a estrutura (referências cruzadas clássicas e em fluxo, fluxos de
//! objetos, reconstrução de arquivos quebrados), `FlateDecode` e demais filtros (ver [`crate::inflate`]), a criptografia
//! padrão com senha (RC4 40/128 e AES-128; revisões 2 a 4), fontes simples e compostas com `ToUnicode`, e posiciona o texto.
//!
//! O que a tabela de um banco mostra: cada valor com onde ele está. Um espaço maior que [`GAP`] vezes o de um espaço da
//! fonte separa duas células; um menor é um espaço dentro da célula.
//!
//! Não lê: AES-256 (revisões 5 e 6), páginas giradas (`/Rotate`), texto vertical, imagens (nem OCR).

mod content;
mod crypt;
mod document;
mod filter;
mod font;
mod layout;
mod object;

use document::{Document, OpenError};
use std::fmt;

/// Quantas larguras de um espaço separam duas células.
pub const GAP: f64 = 1.8;

/// Uma sequência de palavras de uma linha, próximas entre si: uma célula de tabela, o texto e onde começa e termina na página,
/// em pontos a partir da borda esquerda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PdfCell {
    /// Onde começa, em pontos.
    pub left: i32,
    /// Onde termina, em pontos.
    pub right: i32,
    /// O texto.
    pub text: String,
}

impl fmt::Display for PdfCell {
    /// `[left,right] texto`, como [`PdfLine::parse`] lê.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{},{}] {}", self.left, self.right, self.text)
    }
}

/// Uma linha da página, da esquerda para a direita, em células.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PdfLine {
    /// As células.
    pub cells: Vec<PdfCell>,
}

impl PdfLine {
    /// O texto da linha: as células juntas por um espaço.
    pub fn text(&self) -> String {
        self.cells
            .iter()
            .map(|cell| cell.text.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// A linha escrita por [`fmt::Display`]: células `[left,right] texto` separadas por tab. Uma célula fora desse formato
    /// vale inteira, na borda esquerda: o texto de um teste também lê.
    pub fn parse(line: &str) -> Self {
        let cells = line
            .split('\t')
            .map(|cell| {
                let parsed = cell.strip_prefix('[').and_then(|rest| {
                    let (numbers, text) = rest.split_once(']')?;
                    let (left, right) = numbers.split_once(',')?;
                    Some(PdfCell {
                        left: left.parse().ok()?,
                        right: right.parse().ok()?,
                        text: text.strip_prefix(' ').unwrap_or(text).to_owned(),
                    })
                });
                parsed.unwrap_or_else(|| PdfCell {
                    left: 0,
                    right: 0,
                    text: cell.to_owned(),
                })
            })
            .collect();
        Self { cells }
    }
}

impl fmt::Display for PdfLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, cell) in self.cells.iter().enumerate() {
            if index > 0 {
                f.write_str("\t")?;
            }
            write!(f, "{cell}")?;
        }
        Ok(())
    }
}

/// Uma página: as linhas, do alto para baixo.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PdfPage {
    /// As linhas.
    pub lines: Vec<PdfLine>,
}

impl PdfPage {
    /// A página escrita por [`fmt::Display`], uma linha de texto por linha (as em branco não contam).
    pub fn parse(page: &str) -> Self {
        Self {
            lines: page
                .split('\n')
                .filter(|line| !line.trim().is_empty())
                .map(PdfLine::parse)
                .collect(),
        }
    }
}

impl fmt::Display for PdfPage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, line) in self.lines.iter().enumerate() {
            if index > 0 {
                f.write_str("\n")?;
            }
            write!(f, "{line}")?;
        }
        Ok(())
    }
}

/// Por que um PDF não foi lido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PdfFailure {
    /// Pede senha, e a dada (ou nenhuma) não abre.
    Password,
    /// Não é um PDF, ou está quebrado (ou usa algo não suportado, como AES-256).
    Unreadable,
}

impl fmt::Display for PdfFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Password => "pdf asks for a password",
            Self::Unreadable => "pdf unreadable",
        })
    }
}

impl std::error::Error for PdfFailure {}

/// As páginas de `pdf`, abertas com `password` se ele pedir uma. A senha é usada e depois apagada (zerada): nunca guardada nem
/// registrada.
pub fn read(pdf: &[u8], password: Option<&mut [char]>) -> Result<Vec<PdfPage>, PdfFailure> {
    let mut bytes: Vec<u8> = match &password {
        Some(chars) => chars
            .iter()
            .map(|&c| u8::try_from(u32::from(c)).unwrap_or(b'?'))
            .collect(),
        None => Vec::new(),
    };
    let opened = Document::open(pdf, &bytes);
    bytes.fill(0);
    if let Some(chars) = password {
        chars.fill('\0');
    }
    let document = opened.map_err(|error| match error {
        OpenError::Password => PdfFailure::Password,
        OpenError::Unreadable => PdfFailure::Unreadable,
    })?;
    let mut interpreter = content::Interpreter::new(&document);
    Ok(document
        .pages()
        .iter()
        .map(|page| PdfPage {
            lines: layout::lines(interpreter.page(page)),
        })
        .collect())
}

#[cfg(test)]
mod tests;
