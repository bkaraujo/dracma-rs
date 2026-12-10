//! Os documentos dos bancos (`FileDocumentReader`): um PDF é lido em linhas de células e dado ao primeiro layout que o
//! conhece; uma planilha (XLSX, XLS) é lida pelo layout genérico de planilhas; qualquer outro arquivo é tomado como texto, e lido se for o CSV da Flash.

use super::layout::{
    BtgStatement, FlashCsv, PdfLayout, SantanderConsolidated, SantanderStatement, SheetStatement,
    SicoobStatement,
};
use crate::domain::{
    DocumentReader, IngestResult, LAYOUT_KEY, PASSWORD_KEY, ParsedDocument, UNREADABLE_KEY,
};
use br_commons::args;
use br_commons::business::BusinessError;
use br_commons::pdf::{self, PdfFailure, PdfLine};
use br_commons::sheet::{self, SheetError};

/// O leitor.
#[derive(Debug, Clone, Copy, Default)]
pub struct FileDocumentReader;

/// Os layouts, na ordem em que são tentados.
const LAYOUTS: [&dyn PdfLayout; 4] = [
    &BtgStatement,
    &SicoobStatement,
    &SantanderStatement,
    &SantanderConsolidated,
];

impl DocumentReader for FileDocumentReader {
    fn read(&self, content: &[u8], password: Option<&mut [char]>) -> IngestResult<ParsedDocument> {
        if is_sheet(content) {
            return match sheet::read(content) {
                Ok(book) => {
                    if let Some(password) = password {
                        password.fill('\0');
                    }
                    known(SheetStatement::parse(&book))
                }
                Err(SheetError::Encrypted) => Err(BusinessError::validation(PASSWORD_KEY, args![])),
                Err(_) => Err(BusinessError::validation(UNREADABLE_KEY, args![])),
            };
        }
        if !content.starts_with(b"%PDF") {
            if let Some(password) = password {
                password.fill('\0');
            }
            let text = String::from_utf8_lossy(content).replace('\u{feff}', "");
            return known(if FlashCsv::accepts(&text) {
                FlashCsv::parse(&text)
            } else {
                None
            });
        }
        match pdf::read(content, password) {
            Ok(pages) => {
                let lines: Vec<PdfLine> = pages.into_iter().flat_map(|page| page.lines).collect();
                known(
                    LAYOUTS
                        .iter()
                        .find(|layout| layout.accepts(&lines))
                        .and_then(|layout| layout.parse(&lines)),
                )
            }
            Err(PdfFailure::Password) => Err(BusinessError::validation(PASSWORD_KEY, args![])),
            Err(PdfFailure::Unreadable) => Err(BusinessError::validation(UNREADABLE_KEY, args![])),
        }
    }
}

/// Se `content` começa como um XLSX (ZIP) ou um XLS (OLE2).
fn is_sheet(content: &[u8]) -> bool {
    content.starts_with(b"PK")
        || content.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1])
}

fn known(document: Option<ParsedDocument>) -> IngestResult<ParsedDocument> {
    document.ok_or_else(|| BusinessError::validation(LAYOUT_KEY, args![]))
}
